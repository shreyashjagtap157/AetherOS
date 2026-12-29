//! RISC-V64 Sv39 MMU integration (re-exports `aether_sv39_mmu` + `satp` activation).

#![allow(dead_code)]

use core::arch::asm;

pub use aether_sv39_mmu::*;

/// Activate Sv39 address translation with `satp` and flush the TLB (`sfence.vma`).
#[inline]
pub unsafe fn activate_satp(satp: u64) {
    asm!(
        "csrw satp, {0}",
        "sfence.vma zero, zero",
        in(reg) satp,
        options(nostack)
    );
}
