<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">schnorrkel-rattle</h1>

<p align="center">
  <strong>Schnorr signatures on Ristretto255 with Merlin transcripts, with proofs that each byte is the spec's</strong>
  <br />
  The Rust crate <a href="https://github.com/w3f/schnorrkel"><code>schnorrkel</code></a> rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20schnorrkel%200.11.5-1%2C385%20cases-blue" alt="tested against schnorrkel 0.11.5: 1,385 cases" /></a>
  <a href="#what-the-proofs-rest-on"><img src="https://img.shields.io/badge/constant%20time-not%20proved-red" alt="constant time: not proved" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/w3f/schnorrkel"><img src="https://img.shields.io/badge/port%20of-schnorrkel-dea584?logo=rust&amp;logoColor=white" alt="port of: schnorrkel" /></a>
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

> [!CAUTION]
> **Nothing is proved about time.** Expanding keys, the public key of a secret key and signing make no branch, early
> end or address that depends on the secret key, its nonce or the random bytes: that holds for the source, and the
> time of the compiled code is neither proved nor measured. Verifying and decoding branch on public values only.

> [!IMPORTANT]
> **Proved:** STROBE-128 and Merlin's transcripts are the operations that their spec writes out, on a Keccak-f[1600]
> proved against FIPS 202; Ristretto255's encoding and decoding are those of RFC 9496, step by step, and what decoding
> gives is a point of the curve; expanding a key, the public key, signing with given random bytes, verifying and the
> keys and signatures as bytes give exactly what [`specs/Schnorrkel.antt`](schnorrkel/specs/Schnorrkel.antt) defines,
> with the crate's errors; and every signature that `sign` makes, `verifies` accepts with the signer's public key.
> **Only tested:** that the bytes are the crate's, in 1,373 cases and 12 worked examples, and that an encoding does
> not depend on how the point's coordinates are written. **Missing:** batch verification, the Ed25519 forms of secret
> keys, derivation (HDKD), VRFs, multi-signatures, adaptor and ring signatures, serde, and the crate's
> `SigningTranscript` trait. **Limits:** signing with random bytes from the system has no contract, nothing is proved
> about time, and verifying is about 1.5 times slower than the crate; see [Benchmarks](#benchmarks).

schnorrkel signs with Schnorr's scheme on Ristretto255, the group of prime order that RFC 9496 builds from the curve of
Ed25519, and hashes with Merlin, a transcript of labelled messages on the STROBE-128 protocol over Keccak. The key
nonce and the signer's random bytes go into the transcript too, so a weak generator alone does not give the key away.
Polkadot and other Substrate chains sign with it. This library has its keys, signatures and transcripts, with the names
of the crate by Jeff Burdges and isis agora lovecruft.

```rust
use schnorrkel::{ExpansionMode, MiniSecretKey, signing_context};

let pair = MiniSecretKey::from_bytes(&seed)?.expand_to_keypair(ExpansionMode::Uniform);
let signature = pair.sign_simple(b"my-app", message);            // random bytes from the system
let fixed = pair.sign_with_randomness(signing_context(b"my-app").bytes(message), &random);
assert!(pair.public.verify_simple(b"my-app", message, &signature).is_ok());
```

| Claim | Basis |
|:--|:--|
| STROBE-128 and Merlin's `append_message`, `challenge_bytes` and the witness generator are their spec | **Proved** |
| Ristretto255's `encode` and `decode` are RFC 9496's, and a decoded point is on the curve | **Proved** |
| Keys, signatures, signing and verifying are `specs/Schnorrkel.antt`'s, with the crate's errors | **Proved** |
| What `sign` makes, `verifies` accepts with the signer's public key | **Proved**, as a theorem |
| Nothing reads or writes memory that it shouldn't, and no call with a contract panics | **Proved**, for every input |
| Keys, signatures and challenges are the crate's, byte for byte | **Tested**, 1,385 cases |
| The encoding of a point does not depend on its coordinates' form | **Tested**; the port encodes with Z = 1 |
| Signing takes the same time for every key | **No claim**; the source has no secret branch |
| It is as fast as the Rust crate | Merlin is 1.8 times faster; signing 1.1 times and verifying 1.5 times slower |

**Related work.** The crate's [README](https://github.com/w3f/schnorrkel) describes the scheme and its other parts.
Merlin is by Henry de Valence ([merlin.cool](https://merlin.cool)), STROBE by Mike Hamburg, and Ristretto255 is
[RFC 9496](https://www.rfc-editor.org/rfc/rfc9496.html).

## Features

- **schnorrkel 0.11.5's keys and signatures**: `MiniSecretKey` with both expansions, `SecretKey`, `PublicKey`,
  `Keypair`, `Signature` with its marker bit, `SigningContext`, and `SignatureError` with the crate's words.
- **Merlin 3.0.0's `Transcript`** and its random generator, on STROBE-128, with Keccak-f[1600] proved against FIPS 202.
- **Ristretto255**, encoding and decoding, on the curve and field of a proved Ed25519.
- **Proved from a definition**, with the theorem that signatures verify.
- **No `unsafe`.** The one system call, for random bytes, is that of the copied getrandom-rattle.

## Quickstart

You need x86-64 Linux, gcc, Python 3, Rust and [Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`.
Rattle has no package manager and no binary release, so build its compiler from source first. That takes four to six
hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then, from a folder that has the checkout `rattle` built in it:

```bash
git clone https://github.com/jiayaoqijia/schnorrkel-rattle.git
cd schnorrkel-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/schnorrkel.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/schnorrkel.txt

# Time it, here and in Rust
bazel run //bench
(cd bench/rust && cargo run --release)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on three
definitions in [`schnorrkel/specs`](schnorrkel/specs): STROBE-128 and Merlin in `Merlin.antt`, Ristretto255 in
`Ristretto.antt`, and the keys and signatures in `Schnorrkel.antt`. These are their main parts:

```
-- STROBE: begin an operation with its flags, then absorb, overwrite or squeeze; run_f pads and permutes 200 bytes
meta_ad s bytes more = absorb (started s flag_meta_ad more) bytes

-- Merlin: a message is its label, its length in 4 bytes, and itself
append_message s label message = ad (meta_ad (meta_ad s label false) (le32 (length message)) true) message false
challenge_bytes s label n = prf (meta_ad (meta_ad s label false) (le32 n) true) n false

-- Signing: r from the transcript, the nonce and the random bytes; R = rB; k from the transcript and R
sign secret t key random =
    let t1 = with_key t key in
    let r = witness t1 secret.nonce random in
    let R = point_bytes (mult r base_spot) in
    record { R = R; s = (r + challenge t1 R * secret.key) % order }

-- Verifying: [k](-A) + [s]B, encoded, has to be R
verifies public t sig =
    let k = challenge (with_key t public.bytes) sig.R in
    equal (point_bytes (join (mult k (opposite public.point)) (mult sig.s base_spot))) sig.R
```

```mermaid
flowchart LR
    src["<b>schnorrkel/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>schnorrkel/specs</b><br/>STROBE, Merlin, Ristretto, signatures"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>schnorrkel/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees a secret key as `Secret` (its number and nonce), a public key as `Public` (its bytes and its point of
the curve), a signature as `Sig` (R and s), and a transcript as its STROBE state.

| Function | Promise |
|:--|:--|
| `Transcript::new`, `append_message`, `challenge_bytes`, `build_rng`, `rekey_with_witness_bytes`, `finalize`, `fill_bytes` | The STROBE operations of `specs/Merlin.antt`, for messages of fewer than 2³² bytes |
| `MiniSecretKey::expand`, `expand_to_keypair`, `expand_to_public` | `expand_uniform` (Merlin's "ExpandSecretKeys") or `expand_ed25519` (SHA-512, clamped, divided by 8), and `public_of` its number |
| `SecretKey::to_public` | `public_of key`: the bytes of `point_bytes (mult key B)`, and that point |
| `SecretKey::sign_with_randomness`, `Keypair::sign_with_randomness` | `sign` of the key, the transcript, the public key's bytes and the random bytes |
| `PublicKey::verify`, `verify_simple`, `Keypair::verify` | `Ok` exactly when `verifies`; else `EquationFalse` |
| `PublicKey::from_bytes` | `Ok` with `public_of_bytes` when the 32 bytes are a Ristretto255 encoding; else `BytesLengthError` or `PointDecompressionError` |
| `Signature::from_bytes`, `to_bytes` | 64 bytes, R then s with bit 255 set; else `BytesLengthError`, `NotMarkedSchnorrkel`, or `ScalarFormatError` for s not below the order |
| `SecretKey::from_bytes`, `to_bytes`, `MiniSecretKey::from_bytes` | The number and nonce; else `BytesLengthError` or `ScalarFormatError` |

Two theorems carry the scheme:

- **`signatures-verify`** ([`specs/Lemmas/Signatures.antt`](schnorrkel/specs/Lemmas/Signatures.antt)): for every
  secret key, transcript and random bytes, what `sign` makes `verifies` accepts with `public_of` the key's number.
  It uses the group law of the curve, which the copied Ed25519 package proves.
- **`decode-fine`** ([`specs/Lemmas/Ristretto.antt`](schnorrkel/specs/Lemmas/Ristretto.antt)): what Ristretto255's
  decoding gives is a point of the curve, with Z = 1 and T = xy. The proof checks the square root of the ratio and
  the curve's equation from the relations of decoding.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare [`Merlin.antt`](schnorrkel/specs/Merlin.antt) with merlin's `strobe.rs` and `transcript.rs`,
  [`Ristretto.antt`](schnorrkel/specs/Ristretto.antt) with RFC 9496, and
  [`Schnorrkel.antt`](schnorrkel/specs/Schnorrkel.antt) with the crate's `keys.rs` and `sign.rs`.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.
- **The system's random bytes**, for `sign`, `sign_simple` and `generate`: they have no contract, and draw from the
  package `getrandom`, a copy of [getrandom-rattle](https://github.com/jiayaoqijia/getrandom-rattle)'s.

**Nothing is proved about time.** A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| New in `schnorrkel`: STROBE, Merlin, Ristretto255, keys and signatures | 616 | 469 | 760 |
| The whole package `schnorrkel`, with the copied field, points and scalars | 3,467 | 1,017 | 4,580 |
| `tiny_keccak`, `sha512` and `getrandom`, copied | 1,121 | 803 | 4,036 |

The proofs of what is new are mostly about STROBE: the state stays within its rate, each loop of `absorb`,
`overwrite` and `squeeze` keeps the spec's state, and the begin of an operation runs the permutation when its flags
say so. Ristretto255's code is proved line by line against RFC 9496, and the lemma that decoding gives a point of the
curve takes a page of algebra in the field. Keys, signing and verifying are short chains of the callees' contracts.
`tiny_keccak` gained `keccakf_bytes`, one permutation of 200 bytes, with its proof.

## Design

A `Transcript` is a STROBE-128 state of 200 bytes with its position, the start of the current operation and its
flags. Each operation absorbs or overwrites bytes up to the rate of 166 and then runs Keccak-f[1600], as merlin's
`strobe.rs` does. Points come from the Ed25519 package of ed25519-dalek-rattle: field elements in five limbs,
extended coordinates, a table of multiples of the base point that is read without secret addresses, and a
variable-time double multiplication for verifying. Ristretto255 adds its square root of a ratio, encoding and
decoding, with masks for each choice.

### What differs from the crate

- The crate is generic over `SigningTranscript`. Here a signature takes a `Transcript`, and the random bytes of
  signing come either from the system (`sign`) or from the caller (`sign_with_randomness`, the crate's `attach_rng`
  with a generator that gives those bytes).
- Messages, labels and contexts have fewer than 2³² bytes, as a `requires`. Merlin panics on longer ones.
- The public key keeps its point with Z = 1, so a contract can see it as a point of the curve. curve25519-dalek
  encodes the point as its coordinates are; both give the same bytes, which the tests check and the proofs don't.
- `SignatureError::BytesLengthError` has no fields.
- The package also has the copied Ed25519 spec and its theorems, which the curve's lemmas come with.

## API

| Part | Available |
|:--|:--|
| `MiniSecretKey` | `from_bytes`, `to_bytes`, `as_bytes`, `generate`, `expand`, `expand_to_keypair`, `expand_to_public` |
| `SecretKey` | `from_bytes`, `to_bytes`, `generate`, `to_public`, `to_keypair`, `sign_with_randomness`, `sign`, `sign_simple` |
| `PublicKey` | `from_bytes`, `to_bytes`, `verify`, `verify_simple` |
| `Keypair` | `secret`, `public`, `generate`, `sign_with_randomness`, `sign`, `sign_simple`, `verify` |
| `Signature` | `from_bytes`, `to_bytes` |
| `SigningContext`, `signing_context` | `new`, `bytes` |
| `Transcript` | `new`, `append_message`, `challenge_bytes`, `build_rng`; and `rekey_with_witness_bytes`, `finalize`, `fill_bytes` on its generator |
| `SignatureError` | `EquationFalse`, `PointDecompressionError`, `ScalarFormatError`, `BytesLengthError`, `NotMarkedSchnorrkel` |
| `ExpansionMode` | `Uniform`, `Ed25519` |

### What is missing

- Batch verification, and `verify` of many signatures at once.
- The Ed25519 forms of secret keys (`to_ed25519_bytes`, `from_ed25519_bytes`), `Keypair::from_bytes` and `to_bytes`.
- Derivation (HDKD), VRFs, multi-signatures (MuSig), adaptor and ring signatures, and the crate's `cert` module.
- The `SigningTranscript` trait, `Transcript::append_u64`, serde and zeroizing.

## Use it with an AI model

[`skills/schnorrkel-rattle`](skills/schnorrkel-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, what the library doesn't promise, and how to use the contracts in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/schnorrkel-rattle
/plugin install schnorrkel-rattle@schnorrkel-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/schnorrkel-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Sign each block header with a key from a 32-byte seed, in the context "my-chain", and prove that the node's own
> check accepts what it signs.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`schnorrkel/src`](schnorrkel/src) | The code, with its contracts: `strobe.rt`, `transcript.rt`, `ristretto.rt`, `keys.rt`, `sign.rt`, and the copied field, points and scalars |
| [`schnorrkel/specs`](schnorrkel/specs) | STROBE and Merlin, Ristretto255, the signatures, and the theorems |
| [`schnorrkel/proofs`](schnorrkel/proofs) | The proofs |
| [`tiny_keccak`](tiny_keccak), [`sha512`](sha512), [`getrandom`](getrandom) | Keccak-f[1600], SHA-512 and random bytes from Linux, with their proofs, copied |
| [`example`](example) | A small program, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 1,373 cases and compares each with what the Rust crate 0.11.5 gives. In 400, a seed, a
context of up to 39 bytes, a message of up to 299 and 32 random bytes go through both expansions: the secret key, the
public key and the signature must be the crate's, byte for byte, with the crate's random generator fed the same 32
bytes; the signature must verify, the crate's signature read back must verify, and with a zero byte after the message
it must not. 32 more give the public keys of the numbers 0 to 31, 400 give `PublicKey::from_bytes` of encodings and
other bytes (140 are taken), 400 give `Signature::from_bytes` with and without the marker and with s above and below
the order, 100 give `SecretKey::from_bytes`, and 41 give Merlin's challenge after one message.

The same program checks 12 examples worked elsewhere: the encodings of 0 to 3 times the base point from RFC 9496,
three byte strings that the RFC refuses, and the challenge of go-merlin's test. The [quickstart](#quickstart) has the
commands.

<details>
<summary><b>Twelve planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time. For each,
the build's log shows a contract goal that stays open:

- STROBE's `run_f` pads with 0x05 instead of 0x04
- Merlin writes lengths big-endian
- `odd_bit` reads the second limb
- Ristretto's decoding refuses an even t instead of an odd one
- Ristretto's encoding negates by the sign of y instead of x
- the constant 1/8 of the Ed25519 expansion is off by one
- the uniform expansion's label is "ExpandSecretKey"
- the signing context's label is "SigningContexT"
- signing absorbs R under the label "sign:r"
- the witness's label is "signin"
- `verify` compares the encoding with itself
- `Signature::from_bytes` takes a marked signature whose s has a top word of 0 for unmarked

Where a hand-written answer no longer fitted a bug, the bug was planted again with that answer removed, so that the
log shows the goal itself. That was so for nine of them. The code without bugs built again afterwards, with exit
status 0.

</details>

## Benchmarks

The lower the better. `Rust` is `schnorrkel` 0.11.5 with `curve25519-dalek` 4.1.3 and `merlin` 3.0.0, built by rustc
1.97 with LTO, and the last column has AVX2 for the whole program. Messages are 1 KiB.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| expand a key (uniform), with its public key | 33.0 µs | 26.8 µs | 25.2 µs |
| expand a key (Ed25519), with its public key | 31.3 µs | 24.7 µs | 23.1 µs |
| sign | 38.2 µs | 35.5 µs | 34.5 µs |
| verify | 74.8 µs | 50.1 µs | 50.4 µs |
| decode a public key | 6.09 µs | 5.69 µs | 5.70 µs |
| Merlin: 1 KiB and a challenge | 4.24 µs | 7.46 µs | 7.52 µs |

**Merlin is 1.8 times faster than the crate's, signing 1.1 times slower, expanding a key 1.25 times and verifying 1.5
times slower.** The port's STROBE permutes 200 bytes with the proved Keccak of tiny-keccak-rattle. The public key's
multiplication by the base point reads its table without secret addresses, and verifying uses the variable-time
double multiplication of ed25519-dalek-rattle. Where the time goes isn't measured.

These are the best of 9 runs, on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I keep a real key in it?

Not yet. Nobody has audited this code, and nothing is proved about time.

### Are these the signatures of Polkadot?

They are those of `schnorrkel` 0.11.5 with the context that the program gives, which Substrate's `sr25519` uses with
the context "substrate". The tests compare them with the crate's. The VRFs and derived keys of Substrate aren't here.

### Why is the encoding with Z = 1 only tested?

A Ristretto255 encoding depends only on the group element, which RFC 9496 proves on paper. The port divides by Z
before it encodes, so that its contracts speak of points of the curve; that the crate's encoding of the same point
with other coordinates gives the same bytes is checked by the tests, in every signature and public key.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `schnorrkel` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //schnorrkel:schnorrkel.dev` is faster than a build and lists
the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug in it, please report it
[privately](https://github.com/jiayaoqijia/schnorrkel-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

schnorrkel-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`schnorrkel`](https://github.com/w3f/schnorrkel) by isis agora lovecruft, Jeff Burdges and the
Web 3 Foundation, under the BSD 3-Clause license, and [`merlin`](https://github.com/dalek-cryptography/merlin) by Henry
de Valence, under the MIT license. Their texts are in [`licenses`](licenses). They have no part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
