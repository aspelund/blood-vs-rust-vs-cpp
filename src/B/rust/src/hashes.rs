//! One-write hash functions for the protocol's 0..=31 byte keys.
//! Adapted from ahash 0.8.12 and rustc-hash 2.1.3 via A/cpp/hashes.hpp.
//! Original notices in THIRD_PARTY.txt.

fn fold(a: u64, b: u64) -> u64 {
    let product = u128::from(a) * u128::from(b);
    product as u64 ^ (product >> 64) as u64
}

fn read64(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes[..8].try_into().unwrap())
}

fn read32(bytes: &[u8]) -> u64 {
    u32::from_le_bytes(bytes[..4].try_into().unwrap()).into()
}

pub fn ahash(bytes: &[u8]) -> u64 {
    const PAD: u64 = 0x452821e638d01377;
    const INITIAL: u64 = 0xbe5466cf34e90c6c;
    let n = bytes.len();
    let mut buffer = (INITIAL + n as u64).wrapping_mul(6364136223846793005);
    let mut update = |lo, hi| {
        let combined = fold(lo ^ 0xc0ac29b7c97c50ddu64, hi ^ 0x3f84d5b5b5470917u64);
        buffer = (buffer.wrapping_add(PAD) ^ combined).rotate_left(23);
    };
    match n {
        0 => update(0, 0),
        1 => update(bytes[0] as u64, bytes[0] as u64),
        2..=3 => update(
            u16::from_le_bytes([bytes[0], bytes[1]]) as u64,
            bytes[n - 1] as u64,
        ),
        4..=8 => update(read32(bytes), read32(&bytes[n - 4..])),
        9..=16 => update(read64(bytes), read64(&bytes[n - 8..])),
        _ => {
            update(read64(&bytes[n - 16..]), read64(&bytes[n - 8..]));
            update(read64(bytes), read64(&bytes[8..]));
        }
    }
    fold(buffer, PAD).rotate_left((buffer & 63) as u32)
}

pub fn fxhash(bytes: &[u8]) -> u64 {
    let mut a = 0x243f6a8885a308d3;
    let mut b = 0x13198a2e03707344;
    let n = bytes.len();
    match n {
        0 => {}
        1..=3 => {
            a ^= bytes[0] as u64;
            b ^= ((bytes[n - 1] as u64) << 8) | bytes[n / 2] as u64;
        }
        4..=7 => {
            a ^= read32(bytes);
            b ^= read32(&bytes[n - 4..]);
        }
        8..=16 => {
            a ^= read64(bytes);
            b ^= read64(&bytes[n - 8..]);
        }
        _ => {
            let next = fold(a ^ read64(bytes), 0xa4093822299f31d0 ^ read64(&bytes[8..]));
            a = b ^ read64(&bytes[n - 16..]);
            b = next ^ read64(&bytes[n - 8..]);
        }
    }
    (fold(a, b) ^ n as u64)
        .wrapping_mul(0xf1357aea2e62a9c5)
        .rotate_left(26)
}
