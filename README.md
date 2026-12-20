<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">uuid-rattle</h1>

<p align="center">
  <strong>UUIDs, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/uuid-rs/uuid"><code>uuid</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20uuid%201.29.3-287%2C269%20cases-blue" alt="tested against uuid 1.29.3: 287,269 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/uuid-rs/uuid"><img src="https://img.shields.io/badge/port%20of-uuid-dea584?logo=rust&amp;logoColor=white" alt="port of: uuid" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

A UUID is a number of 128 bits that names something, such as a row in a database. This library writes one as text and
reads it back, gives its fields, its version and its order, and makes new ones of versions 4, 7 and 8 from bytes that
you bring. The contracts say what each function does in the words of
[RFC 9562](https://www.rfc-editor.org/rfc/rfc9562), and each build proves them.

```rust
use uuid::{Builder, Uuid, Version};

let id = Uuid::parse_str("{67E55044-10B1-426F-9247-BB680E5FE0C8}").unwrap();
assert_eq!(id.to_string(), "67e55044-10b1-426f-9247-bb680e5fe0c8");
assert_eq!(id.get_version(), Some(Version::Random));

// Bring 16 bytes from a generator that nobody can guess. These are the RFC's example.
let random = [0x91, 0x91, 0x08, 0xf7, 0x52, 0xd1, 0x03, 0x20, 0x1b, 0xac, 0xf8, 0x47, 0xdb, 0x41, 0x48, 0xa8];
let new = Builder::from_random_bytes(random).into_uuid();
assert_eq!(new.to_string(), "919108f7-52d1-4320-9bac-f847db4148a8");
```

> [!IMPORTANT]
> **You have to bring good random bytes.** Nothing here makes random numbers or reads a clock. The proofs say where the
> bytes go, and not how random they are. If somebody can guess the bytes, they know the UUID, and if the bytes repeat,
> so does the UUID.

| Claim | Basis |
|:--|:--|
| `parse_str` accepts exactly the [four forms](#the-four-forms) with digits in either case, and gives the one UUID that the text stands for | **Proved**, for every text |
| If it refuses a text, then no UUID has that text, and the error says which character, group or length is wrong, as [defined here](uuid/specs/Lib.antt) | **Proved** |
| Parsing undoes writing, in each form and in both cases | **Proved**, for every UUID |
| New UUIDs of versions 4, 7 and 8 have the right version and variant, and keep all other bits of your bytes | **Proved** |
| The results and the error messages are those of the Rust crate | **Tested**, in 287,269 cases |
| It takes 25 to 52 % of the Rust crate's time to write, and 25 to 78 % to read. `==` is [slower](#benchmarks) | **Measured**, on one machine |

**Related work.** Two other projects have UUIDs in Rattle.
[rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/uuid) reads and
writes the texts with and without hyphens, and makes versions 4 and 7. It proves the bits of the version and the
variant, where the hyphens stand, and the lengths of what it writes and reads. Which digits are written and which UUID
is read is left open.
[rattle-libs](https://github.com/johnpyp/rattle-libs/tree/e5e4f1ad5a638eefd3b581063ae24d91573d05be/lib/uuid) has more
than this library: all versions, random numbers, the clock and Serde. It proves a short form of 22 characters and the
counter of its version 7, and leaves the usual texts to tests. No code here comes from either one.

## Features

- **Proved against the standard**: [one file](uuid/specs/Lib.antt) defines the fields, the marks and the texts, with the
  section numbers of RFC 9562, and [another](uuid/specs/Examples.antt) computes the RFC's examples with it.
- **A strict parser, and a complete one**: it refuses a text only if no UUID has it.
- **The errors of the Rust crate**, with the same words and places. Their contract is exact too.
- **All 32 digits at once** with AVX2, in safe code under the same contracts.
- **No `panic`**, and every call ends. Two lines are `unsafe`: they take the digits that were written as a `str`, and
  the proof shows that these are UTF-8.
- **Laws for your own proofs**, such as that a version 7 UUID with a later time is greater.

### The four forms

| Form | Text | Length |
|:--|:--|--:|
| hyphenated | `67e55044-10b1-426f-9247-bb680e5fe0c8` | 36 |
| simple | `67e5504410b1426f9247bb680e5fe0c8` | 32 |
| braced | `{67e55044-10b1-426f-9247-bb680e5fe0c8}` | 38 |
| urn | `urn:uuid:67e55044-10b1-426f-9247-bb680e5fe0c8` | 45 |

A parser takes letters in either case, also in `urn:uuid:`. `encode_upper` writes the digits in upper case, and the
prefix in lower case. Nothing else is accepted: no spaces, no other places for hyphens, and no braces without hyphens.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/uuid-rattle.git
cd uuid-rattle
bazel build //...
bazel run //example

# Write what the Rust crate does in each case, and compare that with the proved program
cargo run --release --manifest-path tests/oracle/Cargo.toml -- tests/vectors/all.txt
bazel run //tests/vector_test -- $PWD/tests/vectors/all.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about half a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "uuid_rattle")
local_path_override(module_name = "uuid_rattle", path = "../uuid-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@uuid_rattle//uuid",
    ],
)
```

If your code calls `encode_lower` or `encode_upper`, then the build has to show that the buffer is long enough. Copy
[`bench/proofs/Lib.antt`](bench/proofs/Lib.antt) into your crate, and it finds that proof by itself in most cases.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. These are parts of the
definition that the contracts rest on, from [`uuid/specs/Lib.antt`](uuid/specs/Lib.antt). A UUID is the list of its 16
bytes, a text is the list of its bytes, and `∷` puts one item in front of a list:

```
digit is_upper v = cond (ltb v 10) (b'0' + v) (cond is_upper b'A' b'a' + (v - 10))

simple u [] = []
simple u (byte ∷ rest) = digit u (byte / 16) ∷ digit u (byte % 16) ∷ simple u rest

hyphenated u uuid =
    simple u (part 0 4 uuid)
    ++ b'-' ∷ simple u (part 4 2 uuid)
    ++ b'-' ∷ simple u (part 6 2 uuid)
    ++ b'-' ∷ simple u (part 8 2 uuid)
    ++ b'-' ∷ simple u (part 10 6 uuid)

-- What parse_str accepts, and which UUID that gives
IsTextOf text uuid =
    IsUuid uuid
    × ((lower text ≡ simple false uuid)
      ⊎ (lower text ≡ hyphenated false uuid)
      ⊎ (lower text ≡ braced false uuid)
      ⊎ (lower text ≡ urn false uuid))

-- What parse_str gives
Parses text (Ok uuid) = IsTextOf text uuid
Parses text (Err error) = IsNoText text × (error.field-0 ≡ why text)
```

```mermaid
flowchart LR
    src["<b>uuid/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>uuid/specs</b><br/>what RFC 9562 says"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>uuid/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `parse_str`, `FromStr`, `TryFrom<&str>` | `Parses`: the UUID of the text, or the reason why there is none |
| `try_parse`, `try_parse_ascii` | The UUID of the text, or an error exactly when there is none. The error is always the same |
| `encode_lower`, `encode_upper` of each form | The result is the form's text, it stands at the start of the buffer, and the rest of the buffer stays |
| `Display`, `LowerHex`, `UpperHex` | They write exactly that text. `Display` is in lower case |
| `from_bytes`, `as_bytes`, `into_bytes`, `from_slice` | The same 16 bytes, and an error for a slice of any other length |
| `from_u128`, `as_u128`, `from_u64_pair`, `as_u64_pair`, `from_fields`, `as_fields` | The numbers of the bytes in network order |
| `nil`, `max`, `is_nil`, `is_max` | All bits 0, or all bits 1 |
| `get_version`, `get_version_num`, `get_variant` | What byte 6 and byte 8 say, by the RFC's tables |
| `==`, `<`, `cmp`, `hash` | The bytes are the same, the first byte that differs decides, and a hasher gets the 16 bytes |
| `Builder::from_random_bytes`, `from_custom_bytes`, `Uuid::new_v8` | Your 16 bytes with the bits of version 4 or 8 and of the RFC's variant |
| `Builder::from_unix_timestamp_millis` | The low 48 bits of the time and your ten bytes, with the bits of version 7 and of the variant |
| `with_version`, `with_variant` and their `set_` twins | Only those bits change |

Nothing panics, if a buffer is at least as long as the text. That is a condition of `encode_lower` and `encode_upper`,
and the build checks it where you call them. [`uuid/specs/Lemmas.antt`](uuid/specs/Lemmas.antt) has laws for callers:

| Lemma | Says |
|:--|:--|
| `parse_undoes`, `try_parse_undoes` | If a text is one of some UUID's, then parsing gives that UUID |
| `simple_is_text`, `hyphenated_is_text`, `braced_is_text`, `urn_is_text` | Each form is a text of its UUID, in lower and in upper case |
| `one_uuid` | A text stands for one UUID only |
| `number_back`, `uuid_back`, `fields_back` | A UUID and its number, or its fields, give each other back |
| `order_is` | The order of UUIDs is that of their numbers |
| `equal_is` | `==` is true exactly if all 16 bytes are the same |
| `marked-version`, `marked-variant` | `get_version` and `get_variant` of a new UUID give what it was made with |
| `marked-others`, `marked-low_bits` | All its other bits are yours |
| `time_back`, `time_sorts` | A version 7 UUID holds its time, and one with a later time is greater, up to the year 10889 |

[`example`](example) writes a UUID and reads it again, with a proof that this gives the same UUID and never panics.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: [`uuid/specs/Lib.antt`](uuid/specs/Lib.antt) and the contracts in
  [`uuid/src`](uuid/src).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how random your bytes are, how long a call takes or what can be learnt from its timing. A
program can still end because it has no stack or heap left. The words of an error's `Display` and `Debug` are only
tested. [SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

| Lines, without comments and blank ones | |
|:--|--:|
| Code | 722 |
| Contracts | 119 |
| The definition | 153 |
| The RFC's examples | 68 |
| Proofs, with the laws for callers | 2,775 |

Most texts here have a fixed length. So the proofs lay a UUID out as 16 unknown bytes, and the proof checker computes
what each shuffle does with them. That the 32 digits at the end are the right ones is then a comparison of two lists.
The proofs about errors go by induction, since a wrong text may have any length.

## Design

A UUID has few fixed bits. Here are those of version 7, which the caller's bytes and the time surround:

```mermaid
flowchart LR
    subgraph first["bytes 0 to 5"]
        time["48 bits: milliseconds since 1970"]
    end
    subgraph six["bytes 6 and 7"]
        ver["<b>0111</b>"] --- a["12 of your bits"]
    end
    subgraph eight["bytes 8 to 15"]
        var["<b>10</b>"] --- b["62 of your bits"]
    end
    first --- six --- eight
    classDef mark fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class ver,var mark
```

Version 4 has 122 bits of yours and the marks `0100` and `10` in the same places. One mask and one `or` over all 16
bytes set them.

- **Writing** cuts the 16 bytes into 32 halves, and one shuffle for each 16 looks their digits up in a table. For the
  text with hyphens, four more shuffles put the digits in place with the hyphens between them. The last two of three
  stores overlap, since 36 isn't a multiple of 16.
- **Reading** first moves the five groups together. Each one stands one character further on than in the text without
  hyphens, so five loads of 32 bytes, each from the next character, have them in place. A mask keeps one group of each
  load. Then all 32 characters are tested and turned into numbers at once, and two shifts join them in pairs.
- **What is wrong with a text** is found by a second, slower walk, in [`uuid/src/why.rt`](uuid/src/why.rt). Only
  `parse_str` takes it, and only for a text that it has refused already.

The interface is that of the Rust crate. The code is new.

## API

`Uuid` has `nil`, `max`, `from_bytes`, `from_slice`, `from_u128`, `from_u64_pair`, `from_fields` and `new_v8`, their
counterparts `as_bytes`, `into_bytes`, `as_u128`, `as_u64_pair` and `as_fields`, and `is_nil`, `is_max`, `get_version`,
`get_version_num` and `get_variant`. It reads texts by `parse_str`, `try_parse` and `try_parse_ascii`, and writes them
by `hyphenated()`, `simple()`, `braced()`, `urn()` and `Display`. The types of these forms are in `uuid::fmt`. There are
the four namespaces of the RFC as constants, and `Default`, `AsRef<[u8]>`, `FromStr`, `TryFrom<&str>` and the
conversions from and to `u128`.

`Builder` has `from_bytes`, `from_random_bytes`, `from_unix_timestamp_millis`, `from_custom_bytes`, `with_version`,
`with_variant`, `set_version`, `set_variant`, `as_uuid` and `into_uuid`.

Three things that this library does as the Rust crate does, and that can surprise:

- `from_unix_timestamp_millis` drops the bits of the time above 48 without a word.
- A `ParseChar` error counts places from 0. For a braced text of 38 bytes and a `urn` text of 45 it counts from the
  first digit, and for all other lengths from the start of the text.
- `get_version` is `None` for a UUID of version 0 or 15 that isn't nil or max, and for versions 9 to 14. It doesn't look
  at the variant.

### What is missing

- **Random numbers and the clock**, so there is no `new_v4` and no `now_v7`. Bring the bytes and the time to `Builder`.
- **Versions 1, 3, 5 and 6**, with their timestamps, node names and hashes, and the counter for version 7.
- **Serde**, and the crate's other optional parts.
- The functions with `_le` in their names for Microsoft's order of bytes, `NonNilUuid`, the macro `uuid!`,
  `from_bytes_ref`, the `as_` forms of `hyphenated()` and the others, and parsing into one form only, such as
  `"…".parse::<Simple>()`.
- `Builder` doesn't have the crate's other constructors, such as `from_fields`. Those for versions 4, 7 and 8 and
  `new_v8` aren't `const`, `set_version` and `set_variant` return nothing, and `encode_lower` gives a `&str` and not a
  `&mut str`.
- A `no_std` build, and other systems than x86-64 Linux.

## Use it with an AI model

[`skills/uuid-rattle`](skills/uuid-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/uuid-rattle
/plugin install uuid-rattle@uuid-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/uuid-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read a list of UUIDs, one on each line, and prove that the result has no UUID twice.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`uuid/src`](uuid/src) | The code with its contracts |
| [`uuid/specs`](uuid/specs) | The definition, the RFC's examples, and laws for callers |
| [`uuid/proofs`](uuid/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes what the Rust crate does in each case |
| [`tests/vector_test`](tests/vector_test) | The proved program that compares its own results with that |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program does the same as the Rust crate 1.29.3 in all of 287,269 cases. In 231,269 of them something reads a
text or a slice, and 70,862 of those are accepted. The texts are:

- every byte at every place of each form, and longer and shorter texts
- five groups of every length near the right one, bare, in braces and after the prefix
- every text of up to four characters from a set of ten, and 40,000 longer ones from a smaller set
- 4,000 UUIDs in each form, in lower, upper and mixed case, and each with two mistakes

For a refused text, the comparison includes the `Display` and the `Debug` of the error. The other cases compare fields,
orders, hashes and new UUIDs, and `with_version` and `with_variant` for each version and variant. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Forty-five planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

**Numbers, versions and order**

- `nil` has a 1 in each byte
- `max` has 254 in each byte
- `from_slice` takes the first 16 bytes of a longer slice
- `from_u128` puts the lowest byte first
- `as_u128` takes the lowest byte first
- `from_u64_pair` shifts by 63 and not by 64
- `from_fields` swaps the bytes of the third field
- `as_fields` swaps the bytes of the second field
- `is_nil` is also true for the number 1
- `is_max` looks at the first eight bytes only
- `get_version_num` takes the low half of byte 6
- `get_version` calls every UUID of version 0 nil
- `get_variant` takes the byte 0xC0 for the RFC's variant
- `==` looks at the first eight bytes only
- `cmp` takes the lowest byte first
- `cmp` lets the last eight bytes decide before the first eight
- `hash` leaves out the last byte

**New UUIDs**

- one bit of the variant isn't cleared
- the version goes into the low half of byte 6
- two bytes of the time are swapped
- `with_variant` keeps a bit too many for Microsoft's variant
- `with_version` keeps a bit too many
- version 7 is marked as 6
- version 8 is marked as 4

**Reading**

- the byte 0x1A passes for the first colon of `urn:uuid:`
- nothing looks at the third hyphen
- `g` is a digit
- digits in upper case are refused
- the two halves of a byte are joined with a shift by 7 and not by 8
- the third group is read one character too far
- nothing looks at the closing brace
- the digits after `urn:uuid:` are read one character too early

**Writing**

- `F` is written as `f` in upper case
- the low half of each byte comes first
- character 19 is the digit that belongs after it
- the last hyphen is one place too far
- the closing brace is a `)`
- the prefix is in upper case
- `encode_upper` writes digits in lower case

**Errors**

- the place in a braced text of 38 bytes is counted from the brace, which the Rust crate doesn't do
- the place of a group is counted from 0 and not from 1
- a text of 45 bytes is too long
- a text without hyphens is always refused for its length
- the wanted lengths of the first group and of the others are swapped
- the prefix is only known in lower case

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The time for one UUID of 1,000 random ones, and the lower the better. `Rust` is `uuid` 1.29.3, compiled by rustc 1.97
with LTO. Rattle always assumes a processor with AVX2, and the last column lets rustc assume it too.

| | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| Write with hyphens | **2.67 ns** | 9.41 ns | 7.94 ns |
| Write without hyphens | **1.20 ns** | 4.73 ns | 2.31 ns |
| Write after `urn:uuid:` | **2.68 ns** | 10.29 ns | 8.82 ns |
| `to_string` | **18.6 ns** | 41.5 ns | 43.8 ns |
| Read with hyphens | **6.63 ns** | 10.30 ns | 8.53 ns |
| Read without hyphens | **3.90 ns** | 15.55 ns | 10.58 ns |
| Read after `urn:uuid:` | **7.54 ns** | 22.03 ns | 22.66 ns |
| Refuse a text for its last digit | 4.71 ns | 4.81 ns | **3.67 ns** |
| Refuse it, and say why | **50.4 ns** | 232.7 ns | 228.1 ns |
| Version 4 from random bytes | **0.60 ns** | 2.07 ns | 2.07 ns |
| Version 7 from the time and random bytes | **2.44 ns** | 2.94 ns | 2.66 ns |
| `a < b` | **1.92 ns** | 2.35 ns | 2.35 ns |
| `a == b` | 2.06 ns | 1.04 ns | **1.03 ns** |

Writing takes 25 to 52 % of the Rust crate's time, and reading a valid text 25 to 78 %. Two rows are slower. `==` takes
twice as long here, and refusing a text takes 28 % longer than with AVX2 in Rust.

These are the best of 15 runs on a shared cloud machine (Intel Xeon at 2.2 GHz). Such short loops also depend on
where the compiler puts them, so small differences mean little. `bazel run //bench` and `cargo run --release` in
`bench/rust` time the same source.

## FAQ

### Are the UUIDs unique, or impossible to guess?

That depends on your random bytes alone, and no proof here speaks of it. Take them from the operating system's
generator for secrets, such as `getrandom` on Linux. Even then, don't use a UUID as a password: [section 8 of the
RFC](https://www.rfc-editor.org/rfc/rfc9562#section-8) advises against that.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `uuid` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the definition in `uuid/specs/Lib.antt` and the contracts in `uuid/src`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //uuid:uuid.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/uuid-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

uuid-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface and the words of the errors are those of [`uuid`](https://github.com/uuid-rs/uuid), by Ashley Mannix,
Dylan DPC, Hunar Roop Kahlon and others, which is under the MIT or Apache-2.0 license, as you choose. They have no part
in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
