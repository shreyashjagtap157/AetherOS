//! `AetherOS` Deterministic Property & Adversarial Fuzzing Harness.
//!
//! Exercises `aether-crypto`, `aether-sv39-mmu`, and `aether-runtime-abi`
//! with deterministic PRNG-driven inputs to verify invariants hold under
//! arbitrary/adversarial inputs.

#![allow(missing_docs)]

pub fn xorshift64(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_runtime_abi::{SYS_WRITE, SyscallError, dispatch_syscall};

    #[test]
    fn fuzz_syscall_never_allows_write_without_right() {
        let mut seed = 0xDEAD_BEEF_CAFE_BABEu64;
        for _ in 0..1000 {
            let arg0 = xorshift64(&mut seed);
            let res = dispatch_syscall(0, SYS_WRITE, arg0, 0);
            assert_eq!(res, Err(SyscallError::PermissionDenied));
        }
    }

    #[test]
    fn fuzz_sha256_is_deterministic_across_inputs() {
        let mut seed = 0x1234_5678_9ABC_DEF0u64;
        for _ in 0..200 {
            let v = xorshift64(&mut seed).to_le_bytes();
            let d1 = aether_crypto::sha256(&v);
            let d2 = aether_crypto::sha256(&v);
            assert!(aether_crypto::constant_time_eq(&d1, &d2));
        }
    }
}
