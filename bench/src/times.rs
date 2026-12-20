// Copyright 2026 The uuid-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times each function on 1,000 random UUIDs, one after the other. This file also compiles against the Rust crate
// `uuid`, with which it compares: see README.md.

use std::hint::black_box;
use std::time::Instant;
use uuid::{Builder, Uuid};

const COUNT: usize = 1000;
const REPEATS: usize = 20;
const RUNS: usize = 301;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state ^ self.state >> 32
    }
}

// The least time of all runs, for one call.
fn report<F: FnMut()>(name: &str, mut all: F) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..REPEATS {
            all();
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    let picos = best * 1000 / (COUNT * REPEATS) as u64;
    println!("{:<34} {:>4}.{:02} ns", name, picos / 1000, picos % 1000 / 10);
}

pub fn all() {
    let mut random = Random { state: 20261220 };
    let mut uuids: Vec<Uuid> = Vec::new();
    let mut raw: Vec<[u8; 16]> = Vec::new();
    let mut hyphenated: Vec<[u8; 36]> = Vec::new();
    let mut simple: Vec<[u8; 32]> = Vec::new();
    let mut urn: Vec<[u8; 45]> = Vec::new();
    let mut spoiled: Vec<[u8; 36]> = Vec::new();
    for _ in 0..COUNT {
        let bytes = ((random.next() as u128) << 64 | random.next() as u128).to_be_bytes();
        let uuid = Builder::from_random_bytes(bytes).into_uuid();
        let (mut h, mut s, mut u) = ([0; 36], [0; 32], [0; 45]);
        uuid.hyphenated().encode_lower(&mut h);
        uuid.simple().encode_lower(&mut s);
        uuid.urn().encode_lower(&mut u);
        raw.push(bytes);
        uuids.push(uuid);
        hyphenated.push(h);
        simple.push(s);
        urn.push(u);
        h[35] = b'g';
        spoiled.push(h);
    }

    report("write, hyphenated", || {
        for uuid in black_box(&uuids).iter() {
            black_box(uuid.hyphenated().encode_lower(&mut [0; 36]));
        }
    });
    report("write, simple", || {
        for uuid in black_box(&uuids).iter() {
            black_box(uuid.simple().encode_lower(&mut [0; 32]));
        }
    });
    report("write, urn", || {
        for uuid in black_box(&uuids).iter() {
            black_box(uuid.urn().encode_lower(&mut [0; 45]));
        }
    });
    report("to_string", || {
        for uuid in black_box(&uuids).iter() {
            black_box(uuid.to_string());
        }
    });
    report("read, hyphenated", || {
        for text in black_box(&hyphenated).iter() {
            let _ = black_box(Uuid::try_parse_ascii(text));
        }
    });
    report("read, simple", || {
        for text in black_box(&simple).iter() {
            let _ = black_box(Uuid::try_parse_ascii(text));
        }
    });
    report("read, urn", || {
        for text in black_box(&urn).iter() {
            let _ = black_box(Uuid::try_parse_ascii(text));
        }
    });
    report("refuse the last digit", || {
        for text in black_box(&spoiled).iter() {
            let _ = black_box(Uuid::try_parse_ascii(text));
        }
    });
    report("refuse it and say why", || {
        for text in black_box(&spoiled).iter() {
            let _ = black_box(Uuid::parse_str(std::str::from_utf8(text).unwrap()));
        }
    });
    report("version 4 from random bytes", || {
        for &bytes in black_box(&raw).iter() {
            black_box(Builder::from_random_bytes(bytes).into_uuid());
        }
    });
    report("version 7 from time and bytes", || {
        for bytes in black_box(&raw).iter() {
            let last = bytes.last_chunk::<10>().unwrap();
            black_box(Builder::from_unix_timestamp_millis(black_box(1766188800000), last).into_uuid());
        }
    });
    report("a < b", || {
        let uuids = black_box(&uuids);
        for i in 0..COUNT - 1 {
            black_box(uuids[i] < uuids[i + 1]);
        }
    });
    report("a == b", || {
        let uuids = black_box(&uuids);
        for i in 0..COUNT - 1 {
            black_box(uuids[i] == uuids[i + 1]);
        }
    });
}
