// Copyright 2026 The schnorrkel-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// A key pair from a seed, a signature on a message in a context, and its check, as `schnorrkel` makes them.

use schnorrkel::{ExpansionMode, MiniSecretKey, PublicKey, Signature, signing_context};

fn hex(bytes: &[u8]) -> String {
    let mut s = String::new();
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

fn main() {
    // The seed and the random bytes of the signature would come from the system: `MiniSecretKey::generate` and
    // `Keypair::sign` take them from getrandom.
    let seed = [7u8; 32];
    let random = [42u8; 32];
    let pair = MiniSecretKey::from_bytes(&seed).expect("32 bytes").expand_to_keypair(ExpansionMode::Uniform);
    println!("public key: {}", hex(&pair.public.to_bytes()));
    let context: [u8; 12] = *b"example-app ";
    let message: [u8; 14] = *b"send 5 to Alan";
    let signature = pair.sign_with_randomness(signing_context(&context).bytes(&message), &random);
    let bytes = signature.to_bytes();
    println!("signature: {}", hex(&bytes));
    // Anyone with the public key's bytes can check it.
    let public = PublicKey::from_bytes(&pair.public.to_bytes()).expect("a point");
    let read = Signature::from_bytes(&bytes).expect("64 marked bytes");
    println!("verifies: {}", public.verify_simple(&context, &message, &read).is_ok());
    let other: [u8; 14] = *b"send 9 to Alan";
    println!("verifies for another message: {}", public.verify_simple(&context, &other, &read).is_ok());
    let mut unmarked = bytes;
    unmarked[63] &= 127;
    println!("without the marker of schnorrkel: {:?}", Signature::from_bytes(&unmarked).err());
}
