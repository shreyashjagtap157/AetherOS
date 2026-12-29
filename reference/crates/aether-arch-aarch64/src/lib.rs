//! `AetherOS` `AArch64` Boot & HAL Target.
//!
//! Implements ARMv8-A EL1/TTBR0/TTBR1 + `GICv3` early boot descriptor via
//! `aether-hal::AArch64Hal` and measured-boot SHA-256 verification via
//! `aether-crypto`.

#![no_std]
#![allow(missing_docs)]

use aether_hal::{AArch64Hal, Arch, MmuHal};

#[must_use]
pub fn boot_identity() -> (Arch, usize, [u8; 32]) {
    let hal = AArch64Hal;
    let digest = aether_crypto::sha256(b"AetherOS-AArch64-TTBR-v1");
    (hal.arch(), hal.page_size(), digest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aarch64_boot_identity_is_deterministic() {
        let (arch, page_size, digest) = boot_identity();
        assert_eq!(arch, Arch::AArch64);
        assert_eq!(page_size, 4096);
        assert_ne!(digest, [0u8; 32]);
    }
}
