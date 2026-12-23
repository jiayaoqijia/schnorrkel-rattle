# Security

**Don't use this library in production.** It is a research project, nobody has audited it, and only the newest commit on
`main` gets fixes.

**Nothing is proved about time.** Expanding a key, the public key of a secret key and signing make no branch, early
end or address that depends on the secret number, the nonce, the seed or the random bytes: they branch on lengths and
on public values only. That holds for the source, and whether the compiled code takes the same time for every key is
neither proved nor measured. Verifying, decoding a public key and reading a signature branch on their inputs, which
are public.

**Signing with random bytes from the system has no contract.** `sign`, `sign_simple` and the `generate` functions
draw from getrandom and end the program if the system gives no random bytes. `sign_with_randomness` has the contract.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/schnorrkel-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the keys, the message, the signature or the code that
shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside a slice.
- A result that breaks a function's contract, or keys, signatures or challenges that differ from the Rust crate's.
- A signature that `verify` accepts although `verifies` refuses it, or the reverse.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report:

- Anything about the time of the compiled code.
- The functions that draw random bytes have no contract, and the program ends if the system gives none.
- That an encoding of a point doesn't depend on its coordinates' form is tested, not proved.
- A program can end because it has no stack or heap left.

[RustSec](https://rustsec.org)'s advisory database has no advisory for the Rust crates `schnorrkel` or `merlin`
(looked up on 2026-12-23). It has two for `curve25519-dalek`, which the crate builds on: RUSTSEC-2024-0344, a branch
that the compiler may add to the subtraction of scalars, fixed in 4.1.3, and RUSTSEC-2026-0620, wrong scalar
multiplications in the AVX-512 backend, fixed in 5.1.0. This port shares no code with either: its subtraction of
scalars is its own, and it has no AVX-512 code. Whether the compiled port has branches that the source doesn't is not
checked, as above.

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
