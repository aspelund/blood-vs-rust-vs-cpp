#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Match {
    pub id: u64,
    pub start: u64,
    pub end: u64,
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

#[derive(Clone, Copy, Default)]
struct Edge {
    row: u32,
    output: u32,
}

pub const LANES: usize = 4;

pub struct Dfa {
    class: [u32; 256],
    transitions: Vec<Edge>,
    outputs: Vec<Vec<(u32, u32)>>,
    history: usize,
}

impl Dfa {
    pub fn build(patterns: &[Vec<u8>]) -> Self {
        let trie = Trie::build(patterns);
        let mut outputs = vec![Vec::new()];
        let edges: Vec<_> = trie
            .outputs
            .iter()
            .enumerate()
            .map(|(state, ids)| {
                let output = if ids.is_empty() {
                    0
                } else {
                    outputs.push(
                        ids.iter()
                            .map(|&id| (id, patterns[id as usize].len() as u32))
                            .collect(),
                    );
                    u32::try_from(outputs.len() - 1).expect("too many output states")
                };
                Edge {
                    row: u32::try_from(state * trie.width).expect("transition table too large"),
                    output,
                }
            })
            .collect();

        Self {
            class: trie.class,
            transitions: trie
                .transitions
                .iter()
                .map(|&target| edges[target as usize])
                .collect(),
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
    fn step(&self, edge: Edge, byte: u8) -> Edge {
        self.transitions[edge.row as usize + self.class[byte as usize] as usize]
    }

    #[inline]
    fn record(&self, edge: Edge, end: usize, matches: &mut Vec<Match>) {
        if edge.output != 0 {
            for &(id, length) in &self.outputs[edge.output as usize] {
                matches.push(Match {
                    id: id.into(),
                    start: end as u64 - length as u64,
                    end: end as u64,
                });
            }
        }
    }

    pub fn scan(&self, haystack: &[u8], matches: &mut [Vec<Match>; LANES]) {
        let width = haystack.len() / LANES;
        let mut states = [Edge::default(); LANES];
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
                self.record(states[lane], lane * width + i + 1, &mut matches[lane]);
            }
        }
        let last = LANES - 1;
        for i in width * LANES..haystack.len() {
            states[last] = self.step(states[last], haystack[i]);
            self.record(states[last], i + 1, &mut matches[last]);
        }
    }
}
