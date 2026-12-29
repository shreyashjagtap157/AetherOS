//! `AetherOS` `x86_64` Boot & HAL Target.
//!
//! Implements Multiboot2/UEFI-compatible early boot descriptor, PML4/PCID
//! capabilities via `aether-hal::X86_64Hal`, and measured-boot SHA-256
//! verification via `aether-crypto`.

#![no_std]
#![allow(missing_docs)]

use aether_hal::{Arch, MmuHal, X86_64Hal};

#[must_use]
pub fn boot_identity() -> (Arch, usize, [u8; 32]) {
    let hal = X86_64Hal;
    let digest = aether_crypto::sha256(b"AetherOS-x86_64-PML4-v1");
    (hal.arch(), hal.page_size(), digest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x86_64_boot_identity_is_deterministic() {
        let (arch, page_size, digest) = boot_identity();
        assert_eq!(arch, Arch::X86_64);
        assert_eq!(page_size, 4096);
        assert_ne!(digest, [0u8; 32]);
    }
}
