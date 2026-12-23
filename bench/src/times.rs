// Copyright 2026 The schnorrkel-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times expanding a key, signing, verifying, decoding a public key and one Merlin challenge. This file also compiles
// against the Rust crate `schnorrkel`, through another `api`, with which it compares: see README.md.

use crate::api;
use std::hint::black_box;
use std::time::Instant;

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<40} {:>10}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

pub fn all() {
    let seed = [3u8; 32];
    let random = [5u8; 32];
    let context = *b"benchctx";
    let message = [9u8; 1024];
    let pair = api::keypair(&seed);
    let signature = api::sign(&pair, &context, &message, &random);
    assert!(api::verify(&pair, &context, &message, &signature));
    let public = api::public_bytes(&pair);
    time!("expand a key (uniform), with its public key", 2_000, {
        black_box(api::keypair(black_box(&seed)));
    });
    time!("expand a key (Ed25519), with its public key", 2_000, {
        black_box(api::keypair_ed25519(black_box(&seed)));
    });
    time!("sign 1 KiB", 2_000, {
        black_box(api::sign(black_box(&pair), &context, black_box(&message), &random));
    });
    time!("verify 1 KiB", 2_000, {
        assert!(api::verify(black_box(&pair), &context, black_box(&message), black_box(&signature)));
    });
    time!("decode a public key", 5_000, {
        assert!(api::decode(black_box(&public)));
    });
    time!("Merlin: 1 KiB and a challenge", 20_000, {
        black_box(api::challenge(black_box(&message)));
    });
}
