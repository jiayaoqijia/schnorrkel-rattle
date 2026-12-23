// Copyright 2026 The schnorrkel-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Worked examples that don't come from the oracle: encodings of RFC 9496, appendix A, and the test of the merlin
// crate.

use schnorrkel::{PublicKey, SecretKey, Transcript};

fn digit(byte: u8) -> u8 {
    if byte < b'a' { byte - b'0' } else { byte - b'a' + 10 }
}

fn bytes(hex: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < hex.len() {
        out.push(digit(hex[i]) * 16 + digit(hex[i + 1]));
        i += 2;
    }
    out
}

// The encoding of n times the base point, by the port
fn multiple(n: u8) -> Vec<u8> {
    let mut secret = [0u8; 64];
    secret[0] = n;
    SecretKey::from_bytes(&secret).expect("a small number").to_public().to_bytes().to_vec()
}

// How many are wrong, of how many
pub fn check() -> (usize, usize) {
    let mut wrong = 0;
    let mut all = 0;
    // A.1: multiples of the base point
    let multiples: [&[u8]; 4] = [
        b"0000000000000000000000000000000000000000000000000000000000000000",
        b"e2f2ae0a6abc4e71a884a961c500515f58e30b6aa582dd8db6a65945e08d2d76",
        b"6a493210f7499cd17fecb510ae0cea23a110e8d5b901f8acadd3095c73a3b919",
        b"94741f5d5d52755ece4f23f044ee27d5d1ea1e2bd196b462166b16152a9d0259",
    ];
    let mut n = 0;
    while n < 4 {
        all += 1;
        if multiple(n as u8) != bytes(multiples[n]) {
            wrong += 1;
            println!("wrong: {} times the base point", n);
        }
        // and they decode
        all += 1;
        if PublicKey::from_bytes(&bytes(multiples[n])).is_err() {
            wrong += 1;
            println!("wrong: the encoding of {} times the base point is refused", n);
        }
        n += 1;
    }
    // A.2: bytes that are no encoding (not below p; p itself; a negative s)
    let bad: [&[u8]; 3] = [
        b"ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
        b"edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
        b"0100000000000000000000000000000000000000000000000000000000000000",
    ];
    let mut i = 0;
    while i < 3 {
        all += 1;
        if PublicKey::from_bytes(&bytes(bad[i])).is_ok() {
            wrong += 1;
            println!("wrong: a bad encoding is taken");
        }
        i += 1;
    }
    // The simple transcript of Merlin's tests, with the challenge that go-merlin's test gives for it
    let mut t = Transcript::new(b"test protocol");
    t.append_message(b"some label", b"some data");
    let mut challenge = [0u8; 32];
    t.challenge_bytes(b"challenge", &mut challenge);
    all += 1;
    if challenge.to_vec() != bytes(b"d5a21972d0d5fe320c0d263fac7fffb8145aa640af6e9bca177c03c7efcf0615") {
        wrong += 1;
        println!("wrong: the challenge of merlin's test");
    }
    (wrong, all)
}
