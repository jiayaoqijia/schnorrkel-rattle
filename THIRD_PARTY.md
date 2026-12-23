# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crates `schnorrkel` and `merlin`

`schnorrkel` is copyright (c) 2017-2020 isis agora lovecruft and (c) 2019-2020 Web 3 Foundation, under the [BSD
3-Clause license](licenses/schnorrkel/LICENSE). `merlin` is copyright (c) 2018 Henry de Valence, under the [MIT
license](licenses/merlin/LICENSE). Their names don't endorse this project.

| Files | Follow |
|:--|:--|
| `schnorrkel/src/keys.rt`, `sign.rt`, `lib.rt`, `specs/Schnorrkel.antt` | The interface of `schnorrkel` 0.11.5 and what its `keys.rs`, `context.rs` and `sign.rs` do. The code is new |
| `schnorrkel/src/error.rt` | The variants of its `SignatureError` that keys and signatures use, and their words |
| `schnorrkel/src/strobe.rt`, `transcript.rt`, `specs/Merlin.antt` | merlin 3.0.0's `strobe.rs` and `transcript.rs`. The code is new |

`tests/oracle` and `bench/rust` depend on the crates, and `cargo` downloads them.

## ed25519-dalek-rattle

By the same author, under the GNU General Public License, version 3. The package `schnorrkel` started as a copy of the
package `ed25519_dalek` of
[ed25519-dalek-rattle](https://github.com/jiayaoqijia/ed25519-dalek-rattle/tree/602484bb0d1e89a7610787eaef8ea68465e4aa1e)
at commit `602484b`: its field, points, scalars, bytes and table (`src/field.rt`, `point.rt`, `scalar.rt`,
`bytes.rt`, `table.rt`), its specs and theorems of Ed25519 and of the curve (`specs/Lib.antt`, `Limbs.antt`,
`Examples.antt`, `specs/Lemmas`), and their proofs. Its keys, signing and verifying were removed. What changed:

- module paths, from `Rattle.ed25519_dalek` to `Rattle.schnorrkel`;
- `field::INVSQRT_A_MINUS_D`, a constant of Ristretto255, and `Extended::new` and `parts` in `point.rt`, added;
- `differences`, `no_differences` and `alike` in `proofs/Bytes.antt` made public;
- `specs/Lemmas/Ristretto.antt` and `specs/Lemmas/Signatures.antt` are new, and `specs/Lemmas.antt` names them.

ed25519-dalek-rattle follows `ed25519-dalek` and `curve25519-dalek`, copyright (c) 2016-2021 isis agora lovecruft,
(c) 2016-2021 Henry de Valence and (c) 2025-2026 The Beneficial AI Foundation, under the BSD 3-Clause license, in
[`licenses/ed25519-dalek`](licenses/ed25519-dalek/LICENSE) and [`licenses/curve25519-dalek`](licenses/curve25519-dalek/LICENSE),
and RFC 8032, copyright (c) 2017 IETF Trust and the persons identified as the document authors.

Its folder `sha512` is copied here as it is. It comes from `crypto/sha512` of
[openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle/tree/00ddabe19060a1f93ac50181524127a73b81368f/crypto/sha512)
at commit `00ddabe`, and follows OpenSSL's `crypto/sha/sha512.c`, copyright The OpenSSL Project Authors, under the
[Apache License 2.0](licenses/openssl/LICENSE).

## tiny-keccak-rattle

By the same author, under the same license. The folder `tiny_keccak` is a copy of the one in
[tiny-keccak-rattle](https://github.com/jiayaoqijia/tiny-keccak-rattle/tree/bfb519718dae3649ae2c16e3d5e1bc7d95560377)
at commit `bfb5197`, which follows the Rust crate `tiny-keccak` 2.0.2 by Marek Kotewicz, under the [CC0 license](licenses/tiny-keccak/LICENSE).
`keccakf_bytes` in `tiny_keccak/src/lib.rt`, one permutation of 200 bytes, and its proof in
`tiny_keccak/proofs/Whole.antt` are new.

## getrandom-rattle

By the same author, under the same license. The folder `getrandom` is a copy of the one in
[getrandom-rattle](https://github.com/jiayaoqijia/getrandom-rattle/tree/5a11e8b94711c11a9ac114ee1e27a3f9c3dd82d0)
at commit `5a11e8b`, unchanged. It follows the Rust crate `getrandom`, under the MIT license or the Apache License 2.0,
in [`licenses/getrandom`](licenses/getrandom).

## RFC 9496 and Merlin's tests

`schnorrkel/specs/Ristretto.antt` writes the encoding and decoding of [RFC 9496](https://www.rfc-editor.org/rfc/rfc9496.html)
in AnTT, and `tests/vector_test/src/worked.rs` has encodings from its appendix A. The RFC is copyright (c) 2023 IETF
Trust and the persons identified as the document authors. The same file has the challenge of the simple transcript in
the tests of [go-merlin](https://github.com/gtank/merlin), under the MIT license.
