use std::fs;
use std::hash::{BuildHasher, Hasher};
use std::path::Path;
use std::process::{self, Command, Output};

fn invoke(name: &str, data: &[u8], trace: bool) -> Output {
    invoke_args(name, data, if trace { &["trace"] } else { &[] })
}

fn invoke_args(name: &str, data: &[u8], args: &[&str]) -> Output {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("test-{}-{name}", process::id()));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, data).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_study-rust-a"));
    cmd.arg(&path).args(args);
    let output = cmd.output().unwrap();
    fs::remove_file(path).unwrap();
    output
}

fn check(name: &str, bytes: &[u8], expected: [u64; 9], trace: &str) {
    for traced in [false, true] {
        let output = invoke(name, bytes, traced);
        assert!(output.status.success(), "{:?}", output.stderr);
        let text = String::from_utf8(output.stdout).unwrap();
        let (ns, rest) = text.split_once('\n').unwrap();
        let ns = ns
            .strip_prefix("ns ")
            .unwrap()
            .split(' ')
            .collect::<Vec<_>>();
        assert_eq!(ns.len(), 8);
        assert!(ns.iter().all(|n| n.parse::<u128>().is_ok()));
        let values = expected.map(|n| n.to_string()).join(" ");
        let records = if traced { trace } else { "" };
        assert_eq!(rest, format!("out {values}\n{records}"));
    }
}

fn empty() -> Vec<u8> {
    let mut bytes = vec![0; 28];
    bytes[8] = 1;
    bytes
}

#[test]
fn empty_stages() {
    check("empty", &empty(), [0; 9], "");
}

#[test]
fn overlapping_duplicate_patterns_report_first_pass_only() {
    let mut bytes = 3u32.to_le_bytes().to_vec();
    bytes.extend(b"\x01a\x02aa\x01a");
    bytes.extend(2u32.to_le_bytes());
    bytes.extend(b"aa");
    bytes.extend(3u32.to_le_bytes());
    bytes.extend([0; 16]);
    let sum = 3 * (2 * 65537 + 3 * 2 * 65537 + 2 * 257 + 5);
    check(
        "overlap",
        &bytes,
        [15, sum, 0, 0, 0, 0, 0, 0, 0],
        "m 0 0 1\nm 2 0 1\nm 1 0 2\nm 0 1 2\nm 2 1 2\n",
    );
}

#[test]
fn empty_and_binary_keys_get_fresh_hashers() {
    let mut bytes = empty()[..12].to_vec();
    bytes.extend(2u32.to_le_bytes());
    bytes.extend([0, 2, 0, 255]);
    bytes.extend([0; 12]);
    let keys: [&[u8]; 2] = [&[], &[0, 255]];
    let a = keys.map(|key| {
        let mut h = ahash::RandomState::with_seeds(0, 0, 0, 0).build_hasher();
        h.write(key);
        h.finish()
    });
    let f = keys.map(|key| {
        let mut h = rustc_hash::FxHasher::default();
        h.write(key);
        h.finish()
    });
    check(
        "hash",
        &bytes,
        [
            0,
            0,
            a[0].wrapping_add(a[1]),
            f[0].wrapping_add(f[1]),
            0,
            0,
            0,
            0,
            0,
        ],
        &format!("a {}\na {}\nf {}\nf {}\n", a[0], a[1], f[0], f[1]),
    );
}

#[test]
fn signed_order_overwrites_misses_and_wrapping() {
    let mut bytes = empty()[..16].to_vec();
    bytes.extend(4u32.to_le_bytes());
    for (key, value) in [(0i64, 7u64), (-1, 32), (1, 9), (0, u64::MAX)] {
        bytes.extend(key.to_le_bytes());
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(3u32.to_le_bytes());
    for key in [0i64, 1, 42] {
        bytes.extend(key.to_le_bytes());
    }
    bytes.extend(2u32.to_le_bytes());
    for key in [0i64, 0] {
        bytes.extend(key.to_le_bytes());
    }
    check(
        "tree",
        &bytes,
        [0, 0, 0, 0, 7, 8, u64::MAX, 1001, 2],
        "i 0\ni 0\ni 0\ni 7\ng 18446744073709551615\ng 9\ng 0\nr 18446744073709551615\nr 0\nw -1 32\nw 1 9\n",
    );
}

#[test]
fn range_reports_only_final_inclusive_entries_without_trace() {
    let mut bytes = empty()[..16].to_vec();
    bytes.extend(5u32.to_le_bytes());
    for (key, value) in [(1i64, 9u64), (-1, 2), (0, 7), (-1, 32), (2, 8)] {
        bytes.extend(key.to_le_bytes());
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(0u32.to_le_bytes());
    bytes.extend(1u32.to_le_bytes());
    bytes.extend(0i64.to_le_bytes());
    for (low, high, expected) in [
        ("-1", "1", "2 1001"),
        ("1", "1", "1 40"),
        ("0", "0", "0 0"),
        ("1", "-1", "0 0"),
        ("-9223372036854775808", "9223372036854775807", "3 962031"),
    ] {
        let output = invoke_args("range", &bytes, &["range", low, high]);
        assert!(output.status.success(), "{:?}", output.stderr);
        let text = String::from_utf8(output.stdout).unwrap();
        let mut lines = text.lines();
        assert!(lines.next().unwrap().starts_with("ns "));
        assert_eq!(lines.next(), Some("out 0 0 0 0 2 0 7 962031 3"));
        let (result, ns) = lines.next().unwrap().rsplit_once(' ').unwrap();
        assert_eq!(result, format!("range {expected}"));
        assert!(ns.parse::<u128>().is_ok());
        assert_eq!(lines.next(), None);
    }
}

#[test]
fn rejects_partial_and_trailing_records() {
    let mut bytes = empty();
    bytes.push(0);
    for input in [&bytes[..27], &bytes] {
        let output = invoke("invalid", input, false);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
}
