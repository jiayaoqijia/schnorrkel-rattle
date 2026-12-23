---
name: schnorrkel-rattle
description: "Use schnorrkel-rattle, the Schnorr signatures on Ristretto255 with Merlin transcripts of the crate schnorrkel 0.11.5 (sr25519), with proofs, for Rattle. Use when Rattle code (.rt files) signs or verifies messages with schnorrkel or sr25519 keys, expands a seed into a key pair, uses Merlin transcripts or STROBE, encodes Ristretto255 points, ports Rust code that uses the `schnorrkel` or `merlin` crates, or when a proof has to say that a signature verifies."
license: GPL-3.0-only
---

# schnorrkel-rattle

Keys, signatures and Merlin transcripts with the names of the Rust crate `schnorrkel` 0.11.5 and `merlin` 3.0.0. Its
contracts are proved, so your proofs can build on them.

Before you use it, know what it doesn't give:

- **Nothing is proved about time.** Expanding, the public key and signing have no branch, early end or address that
  depends on secrets, in the source only. Verifying and decoding branch on public values.
- **`sign`, `sign_simple` and `generate` have no contract**, because they draw random bytes from the system. To prove
  things about a signature, call `sign_with_randomness` with the 32 random bytes.
- **Lengths below 2³²**: every message, label and context is a `requires`. Arrays and slices whose length you check
  meet it.
- **Not here:** batch verification, HDKD, VRFs, MuSig, the Ed25519 forms of secret keys, `Keypair::from_bytes`, the
  `SigningTranscript` trait. This is research code that nobody has audited.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `schnorrkel-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/schnorrkel-rattle.git` beside the project. It needs no other repository.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "schnorrkel_rattle")
   local_path_override(module_name = "schnorrkel_rattle", path = "../schnorrkel-rattle")
   ```

3. Add `"@schnorrkel_rattle//schnorrkel"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program, with the short proofs that its lengths are below 2³² in
`example/proofs/Lib.antt`. Copy from it, since every build of the library checks it.

## Call it

```rattle
use schnorrkel::{ExpansionMode, MiniSecretKey, PublicKey, Signature, signing_context};

let pair = MiniSecretKey::from_bytes(&seed)?.expand_to_keypair(ExpansionMode::Uniform); // or Ed25519
let t = signing_context(&context).bytes(&message);           // a Transcript
let signature = pair.sign_with_randomness(t, &random);       // random: &[u8; 32]
let bytes: [u8; 64] = signature.to_bytes();                  // R, then s with bit 255 set
let public = PublicKey::from_bytes(&key_bytes)?;             // Err(PointDecompressionError) if no point
let read = Signature::from_bytes(&bytes)?;                   // Err(NotMarkedSchnorrkel), Err(ScalarFormatError)
let ok = public.verify_simple(&context, &message, &read).is_ok();
```

Substrate's `sr25519` signs with the context `b"substrate"`.

## Prove with it

A contract sees a `SecretKey` as `Secret` (`key`, `nonce`), a `PublicKey` as `Public` (`bytes`, `point`), a
`Keypair` as `Pair`, a `Signature` as `Sig` (`R`, `s`), and a `Transcript` or `SigningContext` as its STROBE state.
`Rattle.schnorrkel.specs.Schnorrkel` has the words; import them in a ghost block on lines of their own:
`ghost {` newline `from Rattle.schnorrkel.specs.Schnorrkel use sign, verifies, public_of` newline `};`.

| After | The fact is |
|:--|:--|
| `mini.expand(mode)` | `mode ≡ types.Uniform → result ≡ expand_uniform mini` and the same for `Ed25519` |
| `secret.to_public()` | `result ≡ public_of secret.key` |
| `secret.sign_with_randomness(t, &public, &random)` | `result ≡ sign secret t public.bytes random` |
| `public.verify(t, &sig)` | `Ok` with `verifies public t sig ≡ true`, or `Err` with it `false` and `EquationFalse` |
| `PublicKey::from_bytes(b)` | `Ok key` with `public_of_bytes b ≡ some key` |
| `Signature::from_bytes(b)` | `Ok sig` with `length b ≡ 64`, `marked b ≡ true`, `sig ≡ signature_of b`, `sig.s < order` |

The theorem `signatures-verify` (`Rattle.schnorrkel.specs.Lemmas.Signatures`) says
`verifies (public_of secret.key) t (sign secret t (public_of secret.key).bytes random) ≡ true`. With the two contracts
above, that proves that a node's own check accepts what it signed with its own public key.

`bazel run //PACKAGE:NAME.dev` lists open goals; only `bazel build` exiting 0 is a verdict.
