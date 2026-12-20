// Copyright 2026 The uuid-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and does each case again with this library.
// The first lines of tests/oracle/src/main.rs say what a line holds.

use std::cmp::Ordering;
use std::hash::{Hash, Hasher};
use uuid::{Builder, Error, Uuid, Variant, Version};

const VERSIONS: [Version; 10] = [
    Version::Nil,
    Version::Mac,
    Version::Dce,
    Version::Md5,
    Version::Random,
    Version::Sha1,
    Version::SortMac,
    Version::SortRand,
    Version::Custom,
    Version::Max,
];
const VARIANTS: [Variant; 4] = [Variant::NCS, Variant::RFC4122, Variant::Microsoft, Variant::Future];

struct Seen(Vec<u8>);

impl Hasher for Seen {
    fn write(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }

    fn finish(&self) -> u64 {
        0
    }
}

fn value(digit: u8) -> u8 {
    if digit <= b'9' { digit - b'0' } else { digit - b'a' + 10 }
}

fn unhex(text: &str) -> Vec<u8> {
    let digits = text.as_bytes();
    let mut bytes = Vec::new();
    if text == "-" {
        return bytes;
    }
    let mut i = 0;
    while i < digits.len() {
        bytes.push(value(digits[i]) << 4 | value(digits[i + 1]));
        i += 2;
    }
    bytes
}

fn push_hex(text: &mut String, bytes: &[u8]) {
    if bytes.is_empty() {
        text.push('-');
    }
    for byte in bytes {
        text.push(char::from(b"0123456789abcdef"[(*byte >> 4) as usize]));
        text.push(char::from(b"0123456789abcdef"[(*byte & 15) as usize]));
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut text = String::new();
    push_hex(&mut text, bytes);
    text
}

fn array<const N: usize>(text: &str) -> [u8; N] {
    let bytes = unhex(text);
    let mut array = [0; N];
    array.copy_from_slice(&bytes);
    array
}

fn uuid(text: &str) -> Uuid {
    Uuid::from_bytes(array::<16>(text))
}

fn shown(result: Result<Uuid, Error>) -> String {
    match result {
        Ok(uuid) => format!("={}", hex(uuid.as_bytes())),
        Err(error) => {
            let (display, debug) = (format!("{}", error), format!("{:?}", error));
            format!("!{}/{}", hex(display.as_bytes()), hex(debug.as_bytes()))
        }
    }
}

// What `Display`, `LowerHex` and `UpperHex` write has to be what the buffers hold.
fn texts(it: Uuid) -> String {
    let mut buffer = Uuid::encode_buffer();
    let all = [
        (it.simple().encode_lower(&mut buffer).to_string(), format!("{}", it.simple())),
        (it.simple().encode_upper(&mut buffer).to_string(), format!("{:X}", it.simple())),
        (it.hyphenated().encode_lower(&mut buffer).to_string(), format!("{}", it)),
        (it.hyphenated().encode_upper(&mut buffer).to_string(), format!("{:X}", it)),
        (it.urn().encode_lower(&mut buffer).to_string(), format!("{:x}", it.urn())),
        (it.urn().encode_upper(&mut buffer).to_string(), format!("{:X}", it.urn())),
        (it.braced().encode_lower(&mut buffer).to_string(), format!("{}", it.braced())),
        (it.braced().encode_upper(&mut buffer).to_string(), format!("{:X}", it.braced())),
    ];
    let mut line = String::new();
    for (i, (written, displayed)) in all.iter().enumerate() {
        if i > 0 {
            line.push(' ');
        }
        if written == displayed {
            push_hex(&mut line, written.as_bytes());
        } else {
            line.push_str("display");
        }
    }
    line
}

fn fields(it: Uuid) -> String {
    let ((d1, d2, d3, d4), (high, low)) = (it.as_fields(), it.as_u64_pair());
    let version = match it.get_version() {
        Some(version) => format!("{:?}", version),
        None => "none".to_string(),
    };
    let mut seen = Seen(Vec::new());
    it.hash(&mut seen);
    let back = Uuid::from_fields(d1, d2, d3, d4) == it
        && Uuid::from_u128(it.as_u128()) == it
        && Uuid::from_u64_pair(high, low) == it;
    format!(
        "{} {} {} {} {} {} {} {} {} {:?} {} {} {}{}",
        d1, d2, d3, hex(d4), it.as_u128(), high, low, it.get_version_num(), version, it.get_variant(), it.is_nil(),
        it.is_max(), hex(&seen.0), if back { "" } else { " not back" }
    )
}

// Every text in UTF-8 also goes through `try_parse`, which has to agree on whether there is a UUID.
fn parsed(bytes: &[u8]) -> String {
    let text = std::str::from_utf8(bytes).unwrap();
    let result = Uuid::parse_str(text);
    if result.ok() != Uuid::try_parse(text).ok() { "try_parse".to_string() } else { shown(result) }
}

fn answer(words: &[&str]) -> String {
    match words[0] {
        "P" => parsed(&unhex(words[1])),
        "A" => shown(Uuid::try_parse_ascii(&unhex(words[1]))),
        "S" => shown(Uuid::from_slice(&unhex(words[1]))),
        "W" => texts(uuid(words[1])),
        "F" => fields(uuid(words[1])),
        "B" => {
            let (version, variant) = (VERSIONS[number(words[2])], VARIANTS[number(words[3])]);
            let one = Builder::from_bytes(array::<16>(words[1])).with_version(version).with_variant(variant);
            let mut other = Builder::from_bytes(array::<16>(words[1]));
            other.set_variant(variant);
            other.set_version(version);
            if one.as_uuid() == other.as_uuid() { hex(one.as_uuid().as_bytes()) } else { "set".to_string() }
        }
        "4" => hex(Builder::from_random_bytes(array::<16>(words[1])).into_uuid().as_bytes()),
        "8" => hex(Uuid::new_v8(array::<16>(words[1])).as_bytes()),
        "7" => {
            let millis: u64 = words[1].parse().unwrap();
            hex(Builder::from_unix_timestamp_millis(millis, &array::<10>(words[2])).into_uuid().as_bytes())
        }
        "C" => {
            let (one, other) = (uuid(words[1]), uuid(words[2]));
            let order = match one.cmp(&other) {
                Ordering::Less => "-1",
                Ordering::Equal => "0",
                Ordering::Greater => "1",
            };
            format!("{} {}", order, one == other)
        }
        _ => "what is this?".to_string(),
    }
}

fn number(text: &str) -> usize {
    text.parse().unwrap()
}

// How many words of a line are the question.
fn asked(kind: &str) -> usize {
    match kind {
        "B" => 4,
        "7" | "C" => 3,
        _ => 2,
    }
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read_to_string(&path) {
        Ok(data) => data,
        Err(error) => {
            println!("can't read {}: {}", path, error);
            std::process::exit(2);
        }
    };
    let (mut cases, mut accepted, mut refused, mut failed) = (0, 0, 0, 0);
    for line in data.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        let count = asked(words[0]);
        let expected = words[count..].join(" ");
        let found = answer(&words[..count]);
        if found != expected {
            failed += 1;
            if failed <= 20 {
                println!("{}\n  here:  {}\n  there: {}", words[..count].join(" "), found, expected);
            }
        }
        cases += 1;
        accepted += expected.starts_with("=") as usize;
        refused += expected.starts_with("!") as usize;
    }
    println!("{} cases, with {} texts or slices accepted and {} refused", cases, accepted, refused);
    println!("{} differ from the Rust crate", failed);
    if failed > 0 || cases == 0 {
        std::process::exit(1);
    }
}
