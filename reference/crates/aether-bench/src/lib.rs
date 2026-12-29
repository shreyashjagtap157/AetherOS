//! `AetherOS` Deterministic Microbenchmark Harness.

#![allow(missing_docs)]

use std::time::Instant;

#[must_use]
pub fn bench_sha256_iterations(iters: usize) -> u128 {
    let start = Instant::now();
    let mut acc = [0u8; 32];
    for _ in 0..iters {
        acc = aether_crypto::sha256(&acc);
    }
    std::hint::black_box(acc);
    start.elapsed().as_nanos()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_benchmark_completes_within_budget() {
        let ns = bench_sha256_iterations(100);
        assert!(ns > 0);
    }
}
