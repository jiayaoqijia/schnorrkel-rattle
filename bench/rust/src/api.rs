// Copyright 2026 The schnorrkel-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What the benchmark calls, with the Rust crate. Signing takes its random bytes from `Fixed`, as the port does.

use rand_core::{CryptoRng, RngCore};
use schnorrkel::context::attach_rng;
use schnorrkel::{ExpansionMode, Keypair, MiniSecretKey, PublicKey, Signature, signing_context};

struct Fixed([u8; 32]);

impl RngCore for Fixed {
    fn next_u32(&mut self) -> u32 {
        unimplemented!()
    }
    fn next_u64(&mut self) -> u64 {
        unimplemented!()
    }
    fn fill_bytes(&mut self, dest: &mut [u8]) {
        dest.copy_from_slice(&self.0[..dest.len()]);
    }
    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand_core::Error> {
        self.fill_bytes(dest);
        Ok(())
    }
}

impl CryptoRng for Fixed {}

pub fn keypair(seed: &[u8; 32]) -> Keypair {
    MiniSecretKey::from_bytes(seed).expect("32 bytes").expand_to_keypair(ExpansionMode::Uniform)
}

pub fn keypair_ed25519(seed: &[u8; 32]) -> Keypair {
    MiniSecretKey::from_bytes(seed).expect("32 bytes").expand_to_keypair(ExpansionMode::Ed25519)
}

pub fn sign(pair: &Keypair, context: &[u8; 8], message: &[u8; 1024], random: &[u8; 32]) -> Signature {
    pair.sign(attach_rng(signing_context(context).bytes(message), Fixed(*random)))
}

pub fn verify(pair: &Keypair, context: &[u8; 8], message: &[u8; 1024], signature: &Signature) -> bool {
    pair.public.verify_simple(context, message, signature).is_ok()
}

pub fn public_bytes(pair: &Keypair) -> [u8; 32] {
    pair.public.to_bytes()
}

pub fn decode(bytes: &[u8; 32]) -> bool {
    PublicKey::from_bytes(bytes).is_ok()
}

pub fn challenge(message: &[u8; 1024]) -> [u8; 32] {
    let mut t = merlin::Transcript::new(b"bench");
    t.append_message(b"m", message);
    let mut out = [0u8; 32];
    t.challenge_bytes(b"c", &mut out);
    out
}
