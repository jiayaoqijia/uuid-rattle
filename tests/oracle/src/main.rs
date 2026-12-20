// Copyright 2026 The uuid-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes what the Rust crate `uuid` 1.29.3 does with many inputs, for the vector test.
//!
//! It takes the path of the file, and creates the folder if need be. Each line is one case, and its words are
//! separated by spaces. Bytes and texts are in hex, and `-` stands for an empty one:
//!
//! - `P text result`: `Uuid::parse_str`. The result is `=` and the 16 bytes, or `!`, the error's `Display`, `/` and its
//!   `Debug`.
//! - `A bytes result`: `Uuid::try_parse_ascii`, with the same results.
//! - `S bytes result`: `Uuid::from_slice`, with the same results.
//! - `W uuid texts`: the simple, hyphenated, urn and braced text, each in lower case and then in upper case.
//! - `F uuid d1 d2 d3 d4 number high low version_num version variant nil max hashed`: what can be read in a UUID.
//!   `hashed` is all that its `Hash` writes.
//! - `B uuid version variant result`: `Builder::from_bytes`, `with_version` and `with_variant`.
//! - `4 bytes result`, `8 bytes result` and `7 millis bytes result`: the constructors of these versions.
//! - `C uuid uuid order equal`: the order is -1, 0 or 1.

use std::fmt::{Debug, Display, Write};
use std::hash::{Hash, Hasher};
use std::path::Path;
use uuid::{Builder, Uuid, Variant, Version};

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

/// Numbers that are the same in every run (splitmix64).
struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ z >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ z >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ z >> 31
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    fn bytes<const N: usize>(&mut self) -> [u8; N] {
        std::array::from_fn(|_| self.next() as u8)
    }

    /// Random bytes, but now and then all the same, or with a version and a variant that mean something.
    fn uuid(&mut self) -> Uuid {
        match self.below(16) {
            0 => Uuid::nil(),
            1 => Uuid::max(),
            2 => Uuid::from_bytes([self.next() as u8; 16]),
            3 => Uuid::from_u128(1 << self.below(128)),
            4 => Uuid::from_u128(u128::MAX ^ 1 << self.below(128)),
            5..=8 => Builder::from_random_bytes(self.bytes()).into_uuid(),
            _ => Uuid::from_bytes(self.bytes()),
        }
    }
}

struct Seen(Vec<u8>);

impl Hasher for Seen {
    fn write(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }

    fn finish(&self) -> u64 {
        0
    }
}

struct Cases {
    text: String,
    count: usize,
}

impl Cases {
    fn hex(&mut self, bytes: &[u8]) {
        if bytes.is_empty() {
            self.text.push('-');
        }
        for byte in bytes {
            write!(self.text, "{byte:02x}").unwrap();
        }
    }

    fn result<E: Display + Debug>(&mut self, result: Result<Uuid, E>) {
        match result {
            Ok(uuid) => {
                self.text.push_str(" =");
                self.hex(uuid.as_bytes());
            }
            Err(error) => {
                self.text.push_str(" !");
                self.hex(error.to_string().as_bytes());
                self.text.push('/');
                self.hex(format!("{error:?}").as_bytes());
            }
        }
        self.end();
    }

    fn end(&mut self) {
        self.text.push('\n');
        self.count += 1;
    }

    fn parse(&mut self, text: &str) {
        self.text.push_str("P ");
        self.hex(text.as_bytes());
        self.result(Uuid::parse_str(text));
    }

    fn ascii(&mut self, bytes: &[u8]) {
        self.text.push_str("A ");
        self.hex(bytes);
        self.result(Uuid::try_parse_ascii(bytes));
    }

    fn slice(&mut self, bytes: &[u8]) {
        self.text.push_str("S ");
        self.hex(bytes);
        self.result(Uuid::from_slice(bytes));
    }

    fn texts(&mut self, uuid: Uuid) {
        self.text.push_str("W ");
        self.hex(uuid.as_bytes());
        for text in forms(uuid) {
            self.text.push(' ');
            self.hex(text.as_bytes());
        }
        self.end();
    }

    fn fields(&mut self, uuid: Uuid) {
        let ((d1, d2, d3, d4), (high, low)) = (uuid.as_fields(), uuid.as_u64_pair());
        let mut seen = Seen(Vec::new());
        uuid.hash(&mut seen);
        self.text.push_str("F ");
        self.hex(uuid.as_bytes());
        write!(self.text, " {d1} {d2} {d3} ").unwrap();
        self.hex(d4);
        write!(self.text, " {} {high} {low} {}", uuid.as_u128(), uuid.get_version_num()).unwrap();
        match uuid.get_version() {
            Some(version) => write!(self.text, " {version:?}").unwrap(),
            None => self.text.push_str(" none"),
        }
        write!(self.text, " {:?} {} {} ", uuid.get_variant(), uuid.is_nil(), uuid.is_max()).unwrap();
        self.hex(&seen.0);
        self.end();
    }

    fn marks(&mut self, bytes: [u8; 16]) {
        for (v, version) in VERSIONS.into_iter().enumerate() {
            for (w, variant) in VARIANTS.into_iter().enumerate() {
                self.text.push_str("B ");
                self.hex(&bytes);
                write!(self.text, " {v} {w} ").unwrap();
                self.hex(Builder::from_bytes(bytes).with_version(version).with_variant(variant).as_uuid().as_bytes());
                self.end();
            }
        }
    }

    fn made(&mut self, kind: char, bytes: [u8; 16], uuid: Uuid) {
        self.text.push(kind);
        self.text.push(' ');
        self.hex(&bytes);
        self.text.push(' ');
        self.hex(uuid.as_bytes());
        self.end();
    }

    fn timed(&mut self, millis: u64, random: [u8; 10]) {
        write!(self.text, "7 {millis} ").unwrap();
        self.hex(&random);
        self.text.push(' ');
        self.hex(Builder::from_unix_timestamp_millis(millis, &random).as_uuid().as_bytes());
        self.end();
    }

    fn compare(&mut self, one: Uuid, other: Uuid) {
        self.text.push_str("C ");
        self.hex(one.as_bytes());
        self.text.push(' ');
        self.hex(other.as_bytes());
        writeln!(self.text, " {} {}", one.cmp(&other) as i8, one == other).unwrap();
        self.count += 1;
    }
}

fn forms(uuid: Uuid) -> [String; 8] {
    let mut buffer = Uuid::encode_buffer();
    [
        uuid.simple().encode_lower(&mut buffer).to_string(),
        uuid.simple().encode_upper(&mut buffer).to_string(),
        uuid.hyphenated().encode_lower(&mut buffer).to_string(),
        uuid.hyphenated().encode_upper(&mut buffer).to_string(),
        uuid.urn().encode_lower(&mut buffer).to_string(),
        uuid.urn().encode_upper(&mut buffer).to_string(),
        uuid.braced().encode_lower(&mut buffer).to_string(),
        uuid.braced().encode_upper(&mut buffer).to_string(),
    ]
}

fn main() {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("name the file to write");
        std::process::exit(2);
    };
    let mut numbers = Numbers(1);
    let mut cases = Cases { text: String::new(), count: 0 };

    // Every byte at every place of every form, and of texts that are one longer or shorter.
    let uuid = Uuid::from_u128(0x67e5_5044_10b1_426f_9247_bb68_0e5f_e0c8);
    for text in forms(uuid).iter().step_by(2) {
        for place in 0..text.len() {
            for byte in 0..=255 {
                let mut bytes = text.clone().into_bytes();
                bytes[place] = byte;
                cases.ascii(&bytes);
                if let Ok(text) = std::str::from_utf8(&bytes) {
                    cases.parse(text);
                }
            }
            for ch in ['-', 'é', 'ℕ', '😀'] {
                let (front, back) = text.split_at(place);
                cases.parse(&format!("{front}{ch}{back}"));
                cases.parse(&format!("{front}{ch}{}", &back[1..]));
                cases.parse(&format!("{front}{ch}"));
                cases.parse(&format!("{ch}{back}"));
            }
            cases.parse(&text[place..]);
            cases.parse(&text[..place]);
            cases.parse(&(text[..place].to_string() + &text[place + 1..]));
        }
    }

    // Texts with five groups of every length near the right one, bare, in braces and after the prefix.
    for lengths in 0..6_usize.pow(5) {
        let mut body = String::new();
        for group in 0..5 {
            let size = [6, 2, 2, 2, 10][group] + lengths / 6_usize.pow(group as u32) % 6;
            if group > 0 {
                body.push('-');
            }
            body.extend(std::iter::repeat_n('a', size));
        }
        if body.len() <= 48 {
            cases.parse(&body);
            cases.parse(&format!("{{{body}}}"));
            cases.parse(&format!("URN:uuid:{body}"));
        }
    }

    // Short texts of the characters that mean something, and all lengths of them.
    let letters = ['-', '{', '}', 'a', 'F', '0', 'g', ':', 'u', 'é'];
    for length in 0..=4_u32 {
        for which in 0..letters.len().pow(length) {
            let text: String = (0..length).map(|i| letters[which / letters.len().pow(i) % letters.len()]).collect();
            cases.parse(&text);
        }
    }
    for _ in 0..40_000 {
        let text: String = (0..numbers.below(50)).map(|_| letters[numbers.below(6)]).collect();
        cases.parse(&text);
    }

    for _ in 0..4_000 {
        let uuid = numbers.uuid();
        cases.texts(uuid);
        cases.fields(uuid);
        for text in forms(uuid) {
            cases.parse(&text);
            let mixed: String = text
                .chars()
                .map(|c| if numbers.below(2) == 0 { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() })
                .collect();
            cases.parse(&mixed);
            // Two mistakes, so that the first one counts.
            let mut spoiled: Vec<char> = mixed.chars().collect();
            for _ in 0..2 {
                let place = numbers.below(spoiled.len());
                match numbers.below(3) {
                    0 => spoiled[place] = letters[numbers.below(letters.len())],
                    1 => spoiled.insert(place, letters[numbers.below(letters.len())]),
                    _ => drop(spoiled.remove(place)),
                }
            }
            cases.parse(&spoiled.into_iter().collect::<String>());
        }

        let bytes = numbers.bytes();
        cases.made('4', bytes, Builder::from_random_bytes(bytes).into_uuid());
        cases.made('8', bytes, Uuid::new_v8(bytes));
        let width = numbers.below(65) as u32;
        cases.timed(numbers.next().checked_shr(width).unwrap_or(0), numbers.bytes());

        // Two that differ in one bit, or hardly at all.
        let other = Uuid::from_u128(uuid.as_u128() ^ 1 << numbers.below(128));
        cases.compare(uuid, other);
        cases.compare(other, uuid);
        cases.compare(uuid, uuid);
        cases.compare(uuid, numbers.uuid());
    }
    for _ in 0..500 {
        cases.marks(numbers.bytes());
    }
    for length in 0..40 {
        let bytes: [u8; 40] = numbers.bytes();
        cases.slice(&bytes[..length]);
    }

    let path = Path::new(&path);
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).expect("can't create the folder");
    }
    std::fs::write(path, &cases.text).expect("can't write the file");
    println!("{} cases", cases.count);
}
