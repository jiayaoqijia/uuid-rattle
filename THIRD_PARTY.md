# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `uuid`

Copyright (c) 2014 The Rust Project Developers, and (c) 2018 Ashley Mannix, Christopher Armstrong, Dylan DPC and Hunar
Roop Kahlon, under the [MIT](licenses/uuid/LICENSE-MIT) or [Apache-2.0](licenses/uuid/LICENSE-APACHE) license, as you
choose.

| Files | Follow |
|:--|:--|
| `uuid/src/lib.rt`, `uuid/src/builder.rt`, `uuid/src/fmt.rt` | The interface of version 1.29.3, and what it does. The code is new |
| `uuid/src/error.rt` | The kinds of errors and their words, from its `src/error.rs` |
| `uuid/src/why.rt`, and `why` in `uuid/specs/Lib.antt` | Which error it reports for which text, from its `src/parser.rs` |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it.

## RFC 9562

`uuid/specs/Lib.antt` writes the rules of [RFC 9562](https://www.rfc-editor.org/rfc/rfc9562.html) in AnTT.
`uuid/specs/Examples.antt` and the example in the README have the RFC's own examples of UUIDs, from its figures and its
appendices A and B. The RFC is copyright (c) 2024 IETF Trust and the persons identified as the document authors.

## UUIDs elsewhere in Rattle

The [README](README.md) names two projects that have them. Nothing here comes from there.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
