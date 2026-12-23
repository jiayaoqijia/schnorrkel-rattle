# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each function computes what [`schnorrkel/specs`](schnorrkel/specs) defines**, for every input:

- STROBE-128 (`src/strobe.rt`): each operation begins as its flags say, runs Keccak-f[1600] when the position reaches
  the rate of 166 bytes, and absorbs, overwrites or squeezes as `specs/Merlin.antt` writes it. The permutation is
  `keccak_f` of tiny_keccak's FIPS 202 spec.
- Merlin (`src/transcript.rt`): `Transcript::new`, `append_message`, `challenge_bytes`, and the generator's
  `rekey_with_witness_bytes`, `finalize` and `fill_bytes` are their STROBE operations, for lengths below 2³².
- Ristretto255 (`src/ristretto.rt`): the square root of a ratio, decoding and encoding are RFC 9496's, step by step.
- Keys (`src/keys.rt`): both expansions of a `MiniSecretKey`, the public key, and the keys as bytes, with the crate's
  errors.
- Signatures (`src/sign.rt`): `sign_with_randomness` gives `sign`, `verify` gives `Ok` exactly when `verifies` holds,
  and signatures as bytes, with the crate's errors.

**Two theorems**, in [`schnorrkel/specs/Lemmas`](schnorrkel/specs/Lemmas):

- `Signatures.signatures-verify`: what `sign` makes, `verifies` accepts with `public_of` the signer's number, for any
  transcript and random bytes.
- `Ristretto.decode-fine`: what decoding gives is a point of the curve, with Z = 1. So a public key from bytes can be
  used in the group law, which the copied Ed25519 package proves.

**The functions with contracts always end and never panic.** Those that draw random bytes end the program if the
system has none.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate in this repository uses `unsafe` or calls foreign code; the package `getrandom` makes the one system call,
  as getrandom-rattle's own pages say. None sets `proved = False`, lists modules as `unproved` or adds an axiom.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the keys, signatures and challenges the crate's? | Tested only, in 1,373 cases and 12 worked ones |
| Does a point's encoding depend on how its coordinates are written? | The port encodes with Z = 1; that this gives the crate's bytes is tested |
| Does `decode` undo `encode`? | Not proved. The tests decode the crate's encodings and compare |
| Is a forged signature hard to make? | Not proved: that is a matter of the discrete logarithm in Ristretto255 and of Merlin as a random oracle |
| Do `sign`, `sign_simple` and `generate` give what the spec says? | No contract, since they draw random bytes. They call the functions with a contract |
| Does the time depend on the key? | Nothing is proved about time. The source of signing has no secret branch |
| Batch verification, HDKD, VRFs, multi-signatures | Not here |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** If they said something other than schnorrkel, Merlin and Ristretto255, the code would compute
  that, and the proofs would hold. Against that, the theorems say what the definitions give, and the vector test
  compares the code with the Rust crate.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of the language**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
