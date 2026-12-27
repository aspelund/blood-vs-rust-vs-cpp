#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Match {
    pub id: u32,
    pub start: u32,
    pub end: u32,
}

struct Trie {
    class: [u32; 256],
    width: usize,
    transitions: Vec<u32>,
    outputs: Vec<Vec<u32>>,
}

impl Trie {
    fn build(patterns: &[Vec<u8>]) -> Self {
        let mut class = [0; 256];
        let mut width = 1;
        for &byte in patterns.iter().flatten() {
            if class[byte as usize] == 0 {
                class[byte as usize] = width;
                width += 1;
            }
        }

        let mut dfa = Self {
            class,
            width: width as usize,
            transitions: vec![0; width as usize],
            outputs: vec![Vec::new()],
        };
        for (id, pattern) in patterns.iter().enumerate() {
            let mut state = 0;
            for &byte in pattern {
                let edge = state * dfa.width + class[byte as usize] as usize;
                if dfa.transitions[edge] == 0 {
                    dfa.transitions[edge] =
                        u32::try_from(dfa.outputs.len()).expect("too many states");
                    dfa.transitions.resize(dfa.transitions.len() + dfa.width, 0);
                    dfa.outputs.push(Vec::new());
                }
                state = dfa.transitions[edge] as usize;
            }
            dfa.outputs[state].push(id as u32);
        }
        dfa.complete();
        dfa
    }

    fn complete(&mut self) {
        let mut failure = vec![0u32; self.outputs.len()];
        let mut queue = Vec::new();
        for &child in &self.transitions[..self.width] {
            if child != 0 {
                queue.push(child);
            }
        }
        let mut head = 0;
        while head < queue.len() {
            let state = queue[head] as usize;
            head += 1;
            let fallback = failure[state] as usize;
            for column in 0..self.width {
                let edge = state * self.width + column;
                let suffix = self.transitions[fallback * self.width + column];
                let child = self.transitions[edge];
                if child == 0 {
                    self.transitions[edge] = suffix;
                } else {
                    queue.push(child);
                    failure[child as usize] = suffix;
                    // Suffix states are strictly shallower, so their outputs
                    // already include every shorter match in the right order.
                    let [direct, inherited] = self
                        .outputs
                        .get_disjoint_mut([child as usize, suffix as usize])
                        .expect("distinct suffix and child");
                    direct.extend_from_slice(inherited);
                }
            }
        }
    }
}

pub const LANES: usize = 4;

pub struct Dfa {
    class: [u32; 256],
    transitions: Vec<u32>,
    width: u32,
    first_accept: u32,
    outputs: Vec<Vec<(u32, u32)>>,
    history: usize,
}

impl Dfa {
    pub fn build(patterns: &[Vec<u8>]) -> Self {
        let trie = Trie::build(patterns);
        // The root has no output, so its row is still zero after this stable
        // partition. An accepting transition needs only a threshold check.
        let (quiet, accepting): (Vec<_>, Vec<_>) =
            (0..trie.outputs.len()).partition(|&id| trie.outputs[id].is_empty());
        let offset =
            |state: usize| u32::try_from(state * trie.width).expect("transition table too large");
        let mut rows = vec![0; trie.outputs.len()];
        let order = quiet.iter().chain(&accepting);
        for (new, &old) in order.clone().enumerate() {
            rows[old] = offset(new);
        }
        let mut transitions = Vec::with_capacity(trie.transitions.len());
        for &state in order {
            let start = state * trie.width;
            transitions.extend(
                trie.transitions[start..start + trie.width]
                    .iter()
                    .map(|&id| rows[id as usize]),
            );
        }
        let outputs = accepting
            .iter()
            .map(|&state| {
                trie.outputs[state]
                    .iter()
                    .map(|&id| (id, patterns[id as usize].len() as u32))
                    .collect()
            })
            .collect();

        Self {
            class: trie.class,
            transitions,
            width: trie.width as u32,
            first_accept: offset(quiet.len()),
            outputs,
            history: patterns
                .iter()
                .map(Vec::len)
                .max()
                .unwrap_or(0)
                .saturating_sub(1),
        }
    }

    #[inline]
    fn step(&self, row: u32, byte: u8) -> u32 {
        self.transitions[row as usize + self.class[byte as usize] as usize]
    }

    #[inline(never)]
    fn emit(&self, row: u32, end: u32, matches: &mut Vec<Match>) {
        let index = (row - self.first_accept) / self.width;
        for &(id, length) in &self.outputs[index as usize] {
            matches.push(Match {
                id,
                start: end - length,
                end,
            });
        }
    }

    pub fn scan(&self, haystack: &[u8], matches: &mut [Vec<Match>; LANES]) {
        let width = haystack.len() / LANES;
        let mut states = [0u32; LANES];
        for lane in 0..LANES {
            matches[lane].clear();
            let start = lane * width;
            // Each lane owns matches ending on its bytes. Only the preceding
            // longest-pattern-minus-one bytes can influence these matches.
            for &byte in &haystack[start.saturating_sub(self.history)..start] {
                states[lane] = self.step(states[lane], byte);
            }
        }
        for i in 0..width {
            for lane in 0..LANES {
                states[lane] = self.step(states[lane], haystack[lane * width + i]);
            }
            for lane in 0..LANES {
                if states[lane] >= self.first_accept {
                    self.emit(
                        states[lane],
                        (lane * width + i + 1) as u32,
                        &mut matches[lane],
                    );
                }
            }
        }
        let last = LANES - 1;
        for i in width * LANES..haystack.len() {
            states[last] = self.step(states[last], haystack[i]);
            if states[last] >= self.first_accept {
                self.emit(states[last], (i + 1) as u32, &mut matches[last]);
            }
        }
    }
}
