---
name: uuid-rattle
description: "Use uuid-rattle, proved UUIDs for Rattle. Use when Rattle code (.rt files) has to read or write UUIDs or GUIDs as text, take them apart, compare them, or make new ones of version 4, 7 or 8, when porting Rust code that uses the `uuid` crate, or when a proof has to say what a UUID's text, version or order is."
license: GPL-3.0-only
---

# uuid-rattle

UUIDs as RFC 9562 defines them, with the interface of the Rust crate `uuid`. Every function has an exact contract, so
your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only, and this library needs a processor with AVX2. On another system, work in a Linux
machine that has a built checkout of [Rattle](https://github.com/anthropics/rattle). This library is proved with
Rattle's commit `3237c1496`.

1. Look for a checkout of `uuid-rattle`. If there is none, clone `https://github.com/jiayaoqijia/uuid-rattle.git` beside
   the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "uuid_rattle")
   local_path_override(module_name = "uuid_rattle", path = "../uuid-rattle")
   ```

3. Add `"@uuid_rattle//uuid"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.
4. If the code calls `encode_lower` or `encode_upper`, the crate needs a default tactic, or the build stops at their
   `requires`. Put this into its `proofs/Lib.antt`:

   ```antt
   from RattleGenerated.Prelude use ThisTarget
   mod proofs ⦃this_target : ThisTarget⦄ where

   pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
   ```

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use uuid::{Builder, Uuid, Version};

// Reads any of the four forms: 36 characters with hyphens, 32 without, and 36 in braces or after `urn:uuid:`
match Uuid::parse_str("67e55044-10b1-426f-9247-bb680e5fe0c8") {
    Ok(uuid) => println!("{} {:?}", uuid, uuid.get_version()),
    Err(error) => println!("{}", error),
}

// Writes without the heap
let uuid = Uuid::from_u128(0x67e55044_10b1_426f_9247_bb680e5fe0c8);
let mut buffer = Uuid::encode_buffer();
let text: &str = uuid.hyphenated().encode_lower(&mut buffer);

// New ones, from the caller's bytes
let v4 = Builder::from_random_bytes(sixteen_random_bytes).into_uuid();
let v7 = Builder::from_unix_timestamp_millis(milliseconds_since_1970, &ten_random_bytes).into_uuid();
```

- **The library makes no random numbers and reads no clock.** There is no `new_v4` and no `now_v7`. Take the bytes from
  the operating system's generator for secrets, and never from a fixed seed, a counter alone or the time. Tell the user
  if the program has no such source. The proofs say nothing about randomness.
- **Parsing accepts every UUID**, whatever its version. If only one is allowed, check `get_version()`, and
  `get_variant()` too, since the version alone doesn't look at the variant.
- **`try_parse` is for texts that are often wrong.** Its error says nothing. `parse_str` also finds out what is wrong,
  which takes about ten times as long, and only for a wrong text.
- **A buffer has to hold the whole text**: 36 bytes for `hyphenated()`, 32 for `simple()`, 38 for `braced()` and 45 for
  `urn()`. `encode_buffer()` is long enough for each of them.
- **Order** is that of the bytes, so version 7 UUIDs sort by their time.
- **Not there**: versions 1, 3, 5 and 6, Serde, the functions with `_le` in their names, `NonNilUuid` and `uuid!`. Use
  `from_u128` in place of `uuid!`.

## Prove with it

In a contract, a `Uuid`, a `Builder` and a form such as `Hyphenated` are the list of the 16 bytes. `Rattle.uuid.specs`
has the definitions:

| Word | Meaning |
|:--|:--|
| `IsUuid uuid` | The list has 16 items, all below 256 |
| `simple u uuid`, `hyphenated u uuid`, `braced u uuid`, `urn u uuid` | The texts, with digits in upper case if `u` is `true` |
| `IsTextOf text uuid` | `text` is one of the four texts of `uuid`, with letters in either case |
| `IsNoText text` | No UUID has this text |
| `Parses text result`, `TriesToParse text result` | What `parse_str` and `try_parse` promise |
| `why text` | The error of `parse_str` for a text that it refuses |
| `version uuid`, `variant uuid` | What `get_version` and `get_variant` give |
| `marked v bytes`, `timed millis random` | A new UUID of version 4 or 8, and of version 7 |
| `order one other`, `equal one other` | What `cmp` and `==` give |

After `let r = Uuid::parse_str(text)`, the fact is `known.parse_str.ensures.value : Parses text.now r`, and after
`encode_lower` it is `known.encode_lower.ensures.text` for the text and `.written` for the buffer.

A value of type `Uuid` alone doesn't say that it has 16 bytes. Call `uuid.as_bytes()` for that: it gives
`range-length` and `range-items`, and the lemma `is_uuid` makes `IsUuid` from them. The example shows it.

`Rattle.uuid.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `is_uuid bytes size small` | `IsUuid bytes`, from what a contract knows of a `[u8; 16]` |
| `number_good n` | `IsUuid (big_endian 16 n)`, for what `from_u128` gives |
| `hyphenated_is_text u uuid good`, and the same for the other forms | `IsTextOf (hyphenated u uuid) uuid` |
| `parse_undoes text uuid result is gives`, `try_parse_undoes` | `result ≡ Ok uuid`, from `is : IsTextOf text uuid` and `gives : Parses text result` |
| `one_uuid text uuid other is is'` | Both are the same |
| `number_back`, `uuid_back`, `fields_back` | The conversions undo each other |
| `order_is one other good good'` | The order is that of the numbers |
| `equal_is one other` | A pair of implications: `equal one other ≡ true`, and `one ≡ other` |
| `marked-version`, `marked-variant`, `marked-others`, `marked-low_bits` | What a new UUID has, and what it keeps |
| `time_back`, `time_sorts` | A version 7 UUID holds its time, and a later time is greater |

Don't let the proof checker unfold `hyphenated` or `why` for an unknown UUID or text. Use the lemmas, and give `cc` or
`grind_qf` only the facts that it needs, as the example does.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
