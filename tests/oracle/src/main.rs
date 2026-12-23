// Copyright 2026 The schnorrkel-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes the cases that tests/vector_test replays, from the Rust crate `schnorrkel` 0.11.5. Each line is one case,
// with its fields in hexadecimal and "-" for no bytes:
//
//   s MINI CONTEXT MESSAGE RANDOM  then, for the uniform and the Ed25519 expansion, SECRET PUBLIC SIGNATURE
//     VERIFIES VERIFIES-OTHER, where the signature is made with RANDOM as the only random bytes, and the other
//     message is MESSAGE with a zero byte after it
//   m SECRET PUBLIC                the public key of a secret key that is a small number, then 32 zeros
//   k BYTES OUTCOME                `PublicKey::from_bytes`: 0 if it takes them, 1 if they are no point
//   g BYTES OUTCOME                `Signature::from_bytes`: 0, or 1 for no marker, 2 for s not below the order
//   x BYTES OUTCOME PUBLIC         `SecretKey::from_bytes`: 0 with the public key, or 2 for a number too large
//   t LABEL DATA CHALLENGE         a Merlin transcript with one message and a challenge of 32 bytes

use rand_core::{CryptoRng, RngCore};
use schnorrkel::context::attach_rng;
use schnorrkel::{ExpansionMode, MiniSecretKey, PublicKey, SecretKey, Signature, SignatureError, signing_context};
use std::fmt::Write as _;
use std::io::Write as _;

// Gives the 32 bytes that it holds, as the random bytes of a signature.
struct Fixed([u8; 32]);

impl RngCore for Fixed {
    fn next_u32(&mut self) -> u32 {
        unimplemented!()
    }
    fn next_u64(&mut self) -> u64 {
        unimplemented!()
    }
    fn fill_bytes(&mut self, dest: &mut [u8]) {
        assert_eq!(dest.len(), 32);
        dest.copy_from_slice(&self.0);
    }
    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand_core::Error> {
        self.fill_bytes(dest);
        Ok(())
    }
}

impl CryptoRng for Fixed {}

// SplitMix64, so that the file is the same on each run
struct Draw(u64);

impl Draw {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next() as u8).collect()
    }
    fn array<const N: usize>(&mut self) -> [u8; N] {
        self.bytes(N).try_into().unwrap()
    }
}

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".to_string();
    }
    let mut s = String::new();
    for b in bytes {
        write!(s, "{:02x}", b).unwrap();
    }
    s
}

fn signed(line: &mut String, mini: &MiniSecretKey, mode: ExpansionMode, context: &[u8], message: &[u8], random: [u8; 32]) {
    let pair = mini.expand_to_keypair(mode);
    let t = attach_rng(signing_context(context).bytes(message), Fixed(random));
    let signature = pair.sign(t);
    let verifies = pair.public.verify_simple(context, message, &signature).is_ok() as u8;
    let mut other = message.to_vec();
    other.push(0);
    let verifies_other = pair.public.verify_simple(context, &other, &signature).is_ok() as u8;
    write!(
        line,
        " {} {} {} {} {}",
        hex(&pair.secret.to_bytes()),
        hex(&pair.public.to_bytes()),
        hex(&signature.to_bytes()),
        verifies,
        verifies_other
    )
    .unwrap();
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    if let Some(parent) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    let mut out = String::new();
    let mut draw = Draw(0x5c4e_0a11_2026);

    for case in 0..400 {
        let mini: [u8; 32] = draw.array();
        let size = (draw.next() % 40) as usize;
        let context = draw.bytes(size);
        let size = if case % 50 == 0 { 0 } else { (draw.next() % 300) as usize };
        let message = draw.bytes(size);
        let random: [u8; 32] = draw.array();
        let key = MiniSecretKey::from_bytes(&mini).unwrap();
        let mut line = format!("s {} {} {} {}", hex(&mini), hex(&context), hex(&message), hex(&random));
        signed(&mut line, &key, ExpansionMode::Uniform, &context, &message, random);
        signed(&mut line, &key, ExpansionMode::Ed25519, &context, &message, random);
        writeln!(out, "{}", line).unwrap();
    }

    for n in 0..32u8 {
        let mut bytes = [0u8; 64];
        bytes[0] = n;
        let secret = SecretKey::from_bytes(&bytes).unwrap();
        writeln!(out, "m {} {}", hex(&bytes), hex(&secret.to_public().to_bytes())).unwrap();
    }

    for case in 0..400 {
        let mut bytes: [u8; 32] = draw.array();
        if case % 4 == 0 {
            // A point's encoding, so that some are taken
            let mut wide = [0u8; 64];
            wide[..32].copy_from_slice(&bytes);
            let s = SecretKey::from_bytes(&{
                let mut b = [0u8; 64];
                b[..31].copy_from_slice(&bytes[..31]);
                b
            });
            bytes = s.unwrap().to_public().to_bytes();
        } else if case % 4 == 1 {
            bytes[31] &= 0x7f;
            bytes[0] &= 0xfe;
        }
        let outcome = match PublicKey::from_bytes(&bytes) {
            Ok(key) => {
                assert_eq!(key.to_bytes(), bytes);
                0
            }
            Err(SignatureError::PointDecompressionError) => 1,
            Err(e) => panic!("{:?}", e),
        };
        writeln!(out, "k {} {}", hex(&bytes), outcome).unwrap();
    }

    for case in 0..400 {
        let mut bytes: [u8; 64] = draw.array();
        match case % 4 {
            0 => bytes[63] &= 0x7f,
            1 => bytes[63] |= 0x80,
            2 => bytes[63] = 0x80 | (bytes[63] & 0x0f),
            _ => bytes[63] = 0x90 | (bytes[63] & 0x01),
        }
        let outcome = match Signature::from_bytes(&bytes) {
            Ok(signature) => {
                assert_eq!(signature.to_bytes(), bytes);
                0
            }
            Err(SignatureError::NotMarkedSchnorrkel) => 1,
            Err(SignatureError::ScalarFormatError) => 2,
            Err(e) => panic!("{:?}", e),
        };
        writeln!(out, "g {} {}", hex(&bytes), outcome).unwrap();
    }

    for case in 0..100 {
        let mut bytes: [u8; 64] = draw.array();
        if case % 2 == 0 {
            bytes[31] &= 0x0f;
        } else {
            bytes[31] |= 0x10;
        }
        match SecretKey::from_bytes(&bytes) {
            Ok(secret) => writeln!(out, "x {} 0 {}", hex(&bytes), hex(&secret.to_public().to_bytes())).unwrap(),
            Err(SignatureError::ScalarFormatError) => writeln!(out, "x {} 2 -", hex(&bytes)).unwrap(),
            Err(e) => panic!("{:?}", e),
        }
    }

    // The test of the merlin crate, and more
    let mut t = merlin::Transcript::new(b"Conformance Test Protocol");
    t.append_message(b"some label", b"some data");
    let mut challenge = [0u8; 32];
    t.challenge_bytes(b"challenge", &mut challenge);
    writeln!(out, "t {} {} {}", hex(b"some label"), hex(b"some data"), hex(&challenge)).unwrap();
    for _ in 0..40 {
        // Merlin takes labels that the program holds, so they come from a list.
        const LABELS: [&[u8]; 4] = [b"", b"x", b"some label", b"a label of more than sixteen bytes"];
        let label = LABELS[(draw.next() % 4) as usize];
        let size = (draw.next() % 400) as usize;
        let data = draw.bytes(size);
        let mut t = merlin::Transcript::new(b"Conformance Test Protocol");
        t.append_message(label, &data);
        let mut challenge = [0u8; 32];
        t.challenge_bytes(b"challenge", &mut challenge);
        writeln!(out, "t {} {} {}", hex(label), hex(&data), hex(&challenge)).unwrap();
    }

    std::fs::File::create(&path).unwrap().write_all(out.as_bytes()).unwrap();
    eprintln!("wrote {}", path);
}
