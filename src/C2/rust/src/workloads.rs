use std::num::Wrapping;
use std::time::Instant;

use crate::dfa::{Dfa, Match};
use crate::fixture::{Fixture, Keys};
use ahash::RandomState;
use rustc_hash::FxHasher;
use std::collections::HashMap;
use std::hash::{BuildHasher, BuildHasherDefault, Hasher};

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
}

fn measure<T>(operation: impl FnOnce() -> T) -> (u128, T) {
    let start = Instant::now();
    let result = operation();
    (start.elapsed().as_nanos(), result)
}

fn scan(ac: &Dfa, input: &Fixture, emit: &mut impl FnMut(Event)) -> (u64, u64) {
    let mut count = 0u64;
    let mut total = Wrapping(0);
    let mut matches = std::array::from_fn(|_| Vec::new());
    for pass in 0..input.repetitions {
        ac.scan(&input.haystack, &mut matches);
        let mut sum = Wrapping(0);
        for lane in &matches {
            count = count.wrapping_add(lane.len() as u64);
            for &m in lane {
                if pass == 0 {
                    emit(Event::Match(m));
                }
                sum +=
                    Wrapping(u64::from(m.id) + 257 * u64::from(m.start) + 65537 * u64::from(m.end));
            }
        }
        total += sum;
    }
    (count, total.0)
}

fn hash_keys<H: Hasher>(keys: &Keys, new_hasher: impl Fn() -> H, mut emit: impl FnMut(u64)) -> u64 {
    let mut sum = Wrapping(0);
    keys.visit(|key| {
        let mut hasher = new_hasher();
        hasher.write(key);
        let hash = hasher.finish();
        emit(hash);
        sum += Wrapping(hash);
    });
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

pub fn run(input: &Fixture, mut emit: impl FnMut(Event)) -> Report {
    let (build_time, ac) = measure(|| Dfa::build(&input.patterns));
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

    let mut map = HashMap::<i64, u64, BuildHasherDefault<FxHasher>>::default();
    let (insert_time, inserted) = measure(|| {
        map.reserve(input.inserts.len());
        reduce(
            input
                .inserts
                .iter()
                .map(|&(key, value)| map.insert(key, value)),
            |old| emit(Event::Insert(old)),
        )
    });
    let (get_time, found) = measure(|| {
        reduce(
            input.queries.iter().map(|key| map.get(key).copied()),
            |value| emit(Event::Get(value)),
        )
    });
    let (remove_time, removed) = measure(|| {
        reduce(input.removals.iter().map(|key| map.remove(key)), |old| {
            emit(Event::Remove(old))
        })
    });
    let (walk_time, walk) = measure(|| {
        let mut h = Wrapping(0u64);
        let mut pairs: Vec<_> = map.iter().map(|(&key, &value)| (key, value)).collect();
        pairs.sort_unstable_by_key(|&(key, _)| key);
        for (key, value) in pairs {
            emit(Event::Walk(key, value));
            h = (h * Wrapping(31) + Wrapping(key as u64)) * Wrapping(31) + Wrapping(value);
        }
        h.0
    });

    Report {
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
            map.len() as u64,
        ],
    }
}
