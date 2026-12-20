# Security

**Don't use this in production.** It is a research project, nobody has audited it, and only the newest commit on `main`
gets fixes.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/uuid-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the input or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.
- A definition that doesn't say what RFC 9562 says.

These are known, so they need no report: the proofs say nothing about time, memory use or timing attacks, and a
program can end because it has no stack or heap left. The library makes no random numbers. If a program gives it bytes
that somebody can guess, then its UUIDs can be guessed too.

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
