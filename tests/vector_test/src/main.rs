// Copyright 2026 The schnorrkel-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Replays the file that tests/oracle wrote, after the worked examples of RFC 9496 and of Merlin. Each case does with
// the proved functions what the oracle did with the Rust crate, and compares the bytes and outcomes, as the comment
// at the top of tests/oracle/src/main.rs lists them.

mod worked;

use schnorrkel::{ExpansionMode, MiniSecretKey, PublicKey, SecretKey, Signature, SignatureError, Transcript, signing_context};

fn digit(byte: u8) -> u8 {
    if byte < b'a' { byte - b'0' } else { byte - b'a' + 10 }
}

// The bytes of the hexadecimal field at `from`, or none for "-", and where the next field starts
fn field(data: &[u8], from: usize) -> (Vec<u8>, usize) {
    let mut out = Vec::new();
    let mut i = from;
    if data[i] == b'-' {
        return (out, i + 2);
    }
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        out.push(digit(data[i]) * 16 + digit(data[i + 1]));
        i += 2;
    }
    (out, i + 1)
}

fn flag(data: &[u8], from: usize) -> (u8, usize) {
    (data[from] - b'0', from + 2)
}

fn signed(data: &[u8], at: usize, mini: &MiniSecretKey, mode: ExpansionMode, context: &[u8], message: &[u8],
    random: &[u8; 32]) -> (bool, usize) {
    if context.len() >= 4294967296 || message.len() >= 4294967295 {
        return (false, at);
    }
    let (secret_bytes, at) = field(data, at);
    let (public_bytes, at) = field(data, at);
    let (signature_bytes, at) = field(data, at);
    let (verifies, at) = flag(data, at);
    let (verifies_other, at) = flag(data, at);
    let pair = mini.expand_to_keypair(mode);
    let mut good = pair.secret.to_bytes().to_vec() == secret_bytes;
    good = good && pair.public.to_bytes().to_vec() == public_bytes;
    let signature = pair.sign_with_randomness(signing_context(context).bytes(message), random);
    good = good && signature.to_bytes().to_vec() == signature_bytes;
    let ok = pair.public.verify_simple(context, message, &signature).is_ok();
    good = good && ok == (verifies == 1);
    let mut other = message.to_vec();
    other.push(0);
    let ok = pair.public.verify_simple(context, &other, &signature).is_ok();
    good = good && ok == (verifies_other == 1);
    // The crate's signature, read back, verifies as the port's does.
    match Signature::from_bytes(&signature_bytes) {
        Ok(theirs) => good = good && pair.public.verify_simple(context, message, &theirs).is_ok() == (verifies == 1),
        Err(_) => good = false,
    }
    (good, at)
}

// Whether the case on the line at `from` agrees, and where the next line starts
fn case(data: &[u8], from: usize) -> (bool, usize) {
    let kind = data[from];
    let at = from + 2;
    if kind == b's' {
        let (mini, at) = field(data, at);
        let (context, at) = field(data, at);
        let (message, at) = field(data, at);
        let (random, at) = field(data, at);
        let mini = MiniSecretKey::from_bytes(&mini).expect("32 bytes");
        let mut r = [0u8; 32];
        r.copy_from_slice(&random);
        let (one, at) = signed(data, at, &mini, ExpansionMode::Uniform, &context, &message, &r);
        let (two, at) = signed(data, at, &mini, ExpansionMode::Ed25519, &context, &message, &r);
        (one && two, at)
    } else if kind == b'm' {
        let (secret, at) = field(data, at);
        let (public, at) = field(data, at);
        let good = match SecretKey::from_bytes(&secret) {
            Ok(secret) => secret.to_public().to_bytes().to_vec() == public,
            Err(_) => false,
        };
        (good, at)
    } else if kind == b'k' {
        let (bytes, at) = field(data, at);
        let (outcome, at) = flag(data, at);
        let good = match PublicKey::from_bytes(&bytes) {
            Ok(key) => outcome == 0 && key.to_bytes().to_vec() == bytes,
            Err(SignatureError::PointDecompressionError) => outcome == 1,
            Err(_) => false,
        };
        (good, at)
    } else if kind == b'g' {
        let (bytes, at) = field(data, at);
        let (outcome, at) = flag(data, at);
        let good = match Signature::from_bytes(&bytes) {
            Ok(signature) => outcome == 0 && signature.to_bytes().to_vec() == bytes,
            Err(SignatureError::NotMarkedSchnorrkel) => outcome == 1,
            Err(SignatureError::ScalarFormatError) => outcome == 2,
            Err(_) => false,
        };
        (good, at)
    } else if kind == b'x' {
        let (bytes, at) = field(data, at);
        let (outcome, at) = flag(data, at);
        let (public, at) = field(data, at);
        let good = match SecretKey::from_bytes(&bytes) {
            Ok(secret) => outcome == 0 && secret.to_public().to_bytes().to_vec() == public && secret.to_bytes().to_vec() == bytes,
            Err(SignatureError::ScalarFormatError) => outcome == 2,
            Err(_) => false,
        };
        (good, at)
    } else {
        let (label, at) = field(data, at);
        let (message, at) = field(data, at);
        let (challenge, at) = field(data, at);
        if message.len() >= 4294967296 {
            return (false, at);
        }
        let mut t = Transcript::new(b"Conformance Test Protocol");
        t.append_message(&label, &message);
        let mut out = [0u8; 32];
        t.challenge_bytes(b"challenge", &mut out);
        (out.to_vec() == challenge, at)
    }
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let (wrong, all) = worked::check();
    println!("worked examples: {} of {} right", all - wrong, all);
    let mut passed = 0;
    let mut failed = 0;
    let mut from = 0;
    while from < data.len() {
        let (good, next) = case(&data, from);
        if good {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = next;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed > 0 || wrong > 0 {
        std::process::exit(1);
    }
}
