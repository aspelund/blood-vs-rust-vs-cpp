//! B+ tree with one maximum-key entry per child. A full page always splits
//! before returning to its parent, leaving space for the next local insertion.

const CAPACITY: usize = 64;
const HALF: usize = CAPACITY / 2;

struct Page {
    keys: [i64; CAPACITY],
    slots: [u64; CAPACITY],
    len: u64,
    prev: u64,
    next: u64,
}

impl Page {
    fn new() -> Self {
        Self {
            keys: [0; CAPACITY],
            slots: [0; CAPACITY],
            len: 0,
            prev: 0,
            next: 0,
        }
    }

    fn len(&self) -> usize {
        self.len as usize
    }

    fn max(&self) -> i64 {
        self.keys[self.len() - 1]
    }

    fn lower_bound(&self, key: i64) -> usize {
        self.keys[..self.len()].partition_point(|&k| k < key)
    }

    fn child_index(&self, key: i64) -> usize {
        self.lower_bound(key).min(self.len() - 1)
    }

    fn insert(&mut self, pos: usize, key: i64, slot: u64) {
        let n = self.len();
        self.keys.copy_within(pos..n, pos + 1);
        self.slots.copy_within(pos..n, pos + 1);
        self.keys[pos] = key;
        self.slots[pos] = slot;
        self.len += 1;
    }

    fn remove(&mut self, pos: usize) {
        let n = self.len();
        self.keys.copy_within(pos + 1..n, pos);
        self.slots.copy_within(pos + 1..n, pos);
        self.len -= 1;
    }
}

pub struct Tree {
    pages: Vec<Page>,
    root: usize,
    height: usize,
    size: usize,
}

impl Tree {
    pub fn new() -> Self {
        // Page zero is a sentinel for both ends of a sibling chain.
        Self {
            pages: vec![Page::new(), Page::new()],
            root: 1,
            height: 0,
            size: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.size
    }

    pub fn get(&self, key: i64) -> Option<u64> {
        let mut page = &self.pages[self.root];
        for _ in 0..self.height {
            page = &self.pages[page.slots[page.child_index(key)] as usize];
        }
        let pos = page.lower_bound(key);
        (pos < page.len() && page.keys[pos] == key).then(|| page.slots[pos])
    }

    pub fn insert(&mut self, key: i64, value: u64) -> Option<u64> {
        let (old, split) = self.insert_at(self.root, self.height, key, value);
        if let Some(right) = split {
            let mut root = Page::new();
            root.insert(0, self.pages[self.root].max(), self.root as u64);
            root.insert(1, self.pages[right].max(), right as u64);
            self.root = self.pages.len();
            self.pages.push(root);
            self.height += 1;
        }
        if old.is_none() {
            self.size += 1;
        }
        old
    }

    fn insert_at(
        &mut self,
        id: usize,
        height: usize,
        key: i64,
        value: u64,
    ) -> (Option<u64>, Option<usize>) {
        let page = &mut self.pages[id];
        if height == 0 {
            let pos = page.lower_bound(key);
            if pos < page.len() && page.keys[pos] == key {
                return (Some(std::mem::replace(&mut page.slots[pos], value)), None);
            }
            page.insert(pos, key, value);
        } else {
            let pos = page.child_index(key);
            let child = page.slots[pos] as usize;
            let (old, split) = self.insert_at(child, height - 1, key, value);
            if old.is_some() {
                return (old, None);
            }
            self.pages[id].keys[pos] = self.pages[child].max();
            if let Some(right) = split {
                let max = self.pages[right].max();
                self.pages[id].insert(pos + 1, max, right as u64);
            }
        }
        let split = (self.pages[id].len() == CAPACITY).then(|| self.split(id));
        (None, split)
    }

    fn split(&mut self, id: usize) -> usize {
        let new_id = self.pages.len();
        let left = &mut self.pages[id];
        let mut right = Page::new();
        right.keys[..HALF].copy_from_slice(&left.keys[HALF..]);
        right.slots[..HALF].copy_from_slice(&left.slots[HALF..]);
        left.len = HALF as u64;
        right.len = HALF as u64;
        right.prev = id as u64;
        right.next = left.next;
        left.next = new_id as u64;
        if right.next != 0 {
            self.pages[right.next as usize].prev = new_id as u64;
        }
        self.pages.push(right);
        new_id
    }

    pub fn remove(&mut self, key: i64) -> Option<u64> {
        let old = self.remove_at(self.root, self.height, key)?;
        self.size -= 1;
        if self.height > 0 && self.pages[self.root].len == 1 {
            self.root = self.pages[self.root].slots[0] as usize;
            self.height -= 1;
        }
        Some(old)
    }

    fn remove_at(&mut self, id: usize, height: usize, key: i64) -> Option<u64> {
        let page = &mut self.pages[id];
        if height == 0 {
            let pos = page.lower_bound(key);
            if pos == page.len() || page.keys[pos] != key {
                return None;
            }
            let old = page.slots[pos];
            page.remove(pos);
            return Some(old);
        }
        let pos = page.child_index(key);
        let child = page.slots[pos] as usize;
        let old = self.remove_at(child, height - 1, key)?;
        if self.pages[child].len() < HALF {
            self.repair(id, pos);
        } else {
            self.pages[id].keys[pos] = self.pages[child].max();
        }
        Some(old)
    }

    fn repair(&mut self, parent: usize, pos: usize) {
        let index = pos.saturating_sub(1);
        let l = self.pages[parent].slots[index] as usize;
        let r = self.pages[parent].slots[index + 1] as usize;
        let [left, right, branch] = self
            .pages
            .get_disjoint_mut([l, r, parent])
            .expect("distinct siblings and parent");
        let (a, b) = (left.len(), right.len());
        if a + b < CAPACITY {
            left.keys[a..a + b].copy_from_slice(&right.keys[..b]);
            left.slots[a..a + b].copy_from_slice(&right.slots[..b]);
            left.len += right.len;
            left.next = right.next;
            branch.remove(index + 1);
            branch.keys[index] = left.max();
            let next = right.next;
            if next != 0 {
                self.pages[next as usize].prev = l as u64;
            }
        } else {
            if a < HALF {
                left.insert(a, right.keys[0], right.slots[0]);
                right.remove(0);
            } else {
                right.insert(0, left.keys[a - 1], left.slots[a - 1]);
                left.len -= 1;
            }
            branch.keys[index] = left.max();
            branch.keys[index + 1] = right.max();
        }
    }

    pub fn walk(&self, descend: bool, mut visit: impl FnMut(i64, u64)) {
        if descend {
            self.visit_page(self.root, self.height, &mut visit);
            return;
        }
        let mut id = self.root;
        for _ in 0..self.height {
            id = self.pages[id].slots[0] as usize;
        }
        while id != 0 {
            let leaf = &self.pages[id];
            for i in 0..leaf.len() {
                visit(leaf.keys[i], leaf.slots[i]);
            }
            id = leaf.next as usize;
        }
    }

    fn visit_page(&self, id: usize, height: usize, visit: &mut impl FnMut(i64, u64)) {
        let page = &self.pages[id];
        if height == 0 {
            for i in 0..page.len() {
                visit(page.keys[i], page.slots[i]);
            }
        } else {
            for &child in &page.slots[..page.len()] {
                self.visit_page(child as usize, height - 1, visit);
            }
        }
    }
}
