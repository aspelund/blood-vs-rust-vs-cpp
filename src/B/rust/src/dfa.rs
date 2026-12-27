#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Match {
    pub id: u64,
    pub start: u64,
    pub end: u64,
}

pub struct Dfa {
    class: [u32; 256],
    width: usize,
    transitions: Vec<u32>,
    outputs: Vec<Vec<u32>>,
}

impl Dfa {
    pub fn build(patterns: &[Vec<u8>]) -> Self {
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

    pub fn scan(&self, patterns: &[Vec<u8>], haystack: &[u8], matches: &mut Vec<Match>) {
        let mut state = 0;
        for (position, &byte) in haystack.iter().enumerate() {
            state =
                self.transitions[state * self.width + self.class[byte as usize] as usize] as usize;
            let end = (position + 1) as u64;
            for &id in &self.outputs[state] {
                matches.push(Match {
                    id: id.into(),
                    start: end - patterns[id as usize].len() as u64,
                    end,
                });
            }
        }
    }
}
