# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Reading a text gives the one UUID that it stands for, and fails only if there is none.** The contracts are in
[`uuid/src/lib.rt`](uuid/src/lib.rt), and the definition is in [`uuid/specs/Lib.antt`](uuid/specs/Lib.antt). For
`parse_str`, the kind of the error, its character, its group and its place are part of the contract.

**Writing gives exactly the text of the chosen form**, at the start of the buffer, and leaves the rest of the buffer
alone. `Display`, `LowerHex` and `UpperHex` write the same texts.

**New UUIDs have the right marks, and keep all other bits.** That holds for versions 4, 7 and 8, for `with_version` and
for `with_variant`.

**The other functions give what the definition says**: the conversions, the version, the variant, the order, equality
and what a hasher gets.

**Laws for callers** are in [`uuid/specs/Lemmas.antt`](uuid/specs/Lemmas.antt). One says that parsing undoes writing,
for every UUID and every form.

**Nothing panics, and every call ends.** `encode_lower` and `encode_upper` need a buffer that is at least as long as the
text, and the build checks that for each call.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an axiom.
- Two lines in [`uuid/src/fmt.rt`](uuid/src/fmt.rt) are `unsafe`. They take the bytes that were written as a `str`
  without a check, and the proof shows that the bytes are UTF-8.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the UUIDs unique, or hard to guess? | Nothing. That depends on the random bytes, and the caller has to bring them |
| Is the time in a version 7 UUID right? | It is the time that the caller gave. Bits above 48 are dropped, as in the Rust crate |
| Does the definition say what RFC 9562 says? | [`uuid/specs/Examples.antt`](uuid/specs/Examples.antt) computes the RFC's examples with it, and the proof checker compares the results. The rest is for a reader to judge |
| What do the `Display` and the `Debug` of an error say? | The test compares them with those of the Rust crate |
| Does `Debug` of a UUID and of the four forms write the right text? | The same |
| Are the constants for the four namespaces right? | The same. They have no contract |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does the time depend on the data? | It depends on the length of a text and on whether it is valid, and `==` and `<` may differ too. Don't rely on either |
| Does it behave as the Rust crate does? | The results are the same in 287,269 cases. The contracts say nothing of the crate |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
