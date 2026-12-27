use std::collections::BTreeMap;
use std::hash::{BuildHasher, Hasher};
use std::num::Wrapping;
use std::ops::RangeInclusive;
use std::time::Instant;

use ahash::RandomState;
use aho_corasick::{AhoCorasick, BuildError, Match};
use rustc_hash::FxHasher;

use crate::fixture::Fixture;

#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    Match(Match),
    AHash(u64),
    FxHash(u64),
    Insert(u64),
    Get(u64),
    Remove(u64),
    Walk(i64, u64),
}

pub struct Report {
    pub nanos: [u128; 8],
    pub outputs: [u64; 9],
    pub range: Option<RangeReport>,
}

pub struct RangeReport {
    pub count: usize,
    pub checksum: u64,
    pub nanos: u128,
}

fn measure<T>(operation: impl FnOnce() -> T) -> (u128, T) {
    let start = Instant::now();
    let result = operation();
    (start.elapsed().as_nanos(), result)
}

fn scan(ac: &AhoCorasick, input: &Fixture, emit: &mut impl FnMut(Event)) -> (u64, u64) {
    let mut count = 0u64;
    let mut total = Wrapping(0);
    for pass in 0..input.repetitions {
        let matches: Vec<Match> = ac.find_overlapping_iter(&input.haystack).collect();
        count = count.wrapping_add(matches.len() as u64);
        let mut sum = Wrapping(0);
        for m in matches {
            if pass == 0 {
                emit(Event::Match(m));
            }
            // All three components fit in u32 by the fixture format.
            sum += Wrapping(
                m.pattern().as_usize() as u64 + 257 * m.start() as u64 + 65537 * m.end() as u64,
            );
        }
        total += sum;
    }
    (count, total.0)
}

fn hash_keys<H: Hasher>(
    keys: &[Vec<u8>],
    new_hasher: impl Fn() -> H,
    mut emit: impl FnMut(u64),
) -> u64 {
    let mut sum = Wrapping(0);
    for key in keys {
        let mut hasher = new_hasher();
        hasher.write(key);
        let hash = hasher.finish();
        emit(hash);
        sum += Wrapping(hash);
    }
    sum.0
}

fn reduce(values: impl Iterator<Item = Option<u64>>, mut emit: impl FnMut(u64)) -> u64 {
    let mut sum = Wrapping(0);
    for old in values {
        let value = old.unwrap_or_default();
        emit(value);
        sum += Wrapping(value);
    }
    sum.0
}

fn walk_step(h: Wrapping<u64>, key: i64, value: u64) -> Wrapping<u64> {
    (h * Wrapping(31) + Wrapping(key as u64)) * Wrapping(31) + Wrapping(value)
}

fn query(tree: &BTreeMap<i64, u64>, bounds: RangeInclusive<i64>) -> RangeReport {
    let (nanos, (count, checksum)) = measure(|| {
        let mut count = 0;
        let mut h = Wrapping(0);
        if !bounds.is_empty() {
            for (&key, &value) in tree.range(bounds) {
                count += 1;
                h = walk_step(h, key, value);
            }
        }
        (count, h.0)
    });
    RangeReport {
        count,
        checksum,
        nanos,
    }
}

pub fn run(
    input: &Fixture,
    bounds: Option<RangeInclusive<i64>>,
    mut emit: impl FnMut(Event),
) -> Result<Report, BuildError> {
    let (build_time, ac) = measure(|| AhoCorasick::new(&input.patterns));
    let ac = ac?;
    let (scan_time, (count, scan_sum)) = measure(|| scan(&ac, input, &mut emit));

    let state = RandomState::with_seeds(0, 0, 0, 0);
    let (ah_time, ah) = measure(|| {
        hash_keys(
            &input.keys,
            || state.build_hasher(),
            |hash| emit(Event::AHash(hash)),
        )
    });
    let (fx_time, fx) = measure(|| {
        hash_keys(&input.keys, FxHasher::default, |hash| {
            emit(Event::FxHash(hash))
        })
    });

    let mut tree = BTreeMap::new();
    let (insert_time, inserted) = measure(|| {
        reduce(
            input
                .inserts
                .iter()
                .map(|&(key, value)| tree.insert(key, value)),
            |old| emit(Event::Insert(old)),
        )
    });
    let (get_time, found) = measure(|| {
        reduce(
            input.queries.iter().map(|key| tree.get(key).copied()),
            |value| emit(Event::Get(value)),
        )
    });
    let (remove_time, removed) = measure(|| {
        reduce(input.removals.iter().map(|key| tree.remove(key)), |old| {
            emit(Event::Remove(old))
        })
    });
    let (walk_time, walk) = measure(|| {
        let mut h = Wrapping(0u64);
        for (&key, &value) in &tree {
            emit(Event::Walk(key, value));
            h = walk_step(h, key, value);
        }
        h.0
    });

    Ok(Report {
        range: bounds.map(|bounds| query(&tree, bounds)),
        nanos: [
            build_time,
            scan_time,
            ah_time,
            fx_time,
            insert_time,
            get_time,
            remove_time,
            walk_time,
        ],
        outputs: [
            count,
            scan_sum,
            ah,
            fx,
            inserted,
            found,
            removed,
            walk,
            tree.len() as u64,
        ],
    })
}
