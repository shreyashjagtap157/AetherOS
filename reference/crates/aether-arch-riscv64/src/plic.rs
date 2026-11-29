//! RISC-V Platform-Level Interrupt Controller (PLIC) driver.
//!
//! Supports priority configuration, S-mode context enablement, threshold
//! configuration, and atomic claim/complete cycles.

#![allow(dead_code)]

use core::ptr::{read_volatile, write_volatile};

/// Default QEMU `virt` PLIC MMIO base (overridden by FDT when discovered).
pub const PLIC_BASE_DEFAULT: usize = 0x0c00_0000;

/// PLIC register offsets.
const PLIC_PRIORITY_BASE: usize = 0x0000;
const PLIC_PENDING_BASE: usize = 0x1000;
const PLIC_ENABLE_STRIDE: usize = 0x80;
const PLIC_ENABLE_BASE: usize = 0x2000;
const PLIC_CONTEXT_BASE: usize = 0x20_0000;
const PLIC_CONTEXT_STRIDE: usize = 0x1000;
const PLIC_THRESHOLD_OFF: usize = 0x00;
const PLIC_CLAIM_OFF: usize = 0x04;

/// Runtime PLIC controller handle.
pub struct Plic {
    base: usize,
}

impl Plic {
    pub const fn new(base: usize) -> Self {
        Self { base }
    }

    /// Set interrupt source `irq` priority (0 = disabled, 1..=7 = active).
    pub unsafe fn set_priority(&self, irq: u32, priority: u32) {
        let addr = (self.base + PLIC_PRIORITY_BASE + (irq as usize) * 4) as *mut u32;
        write_volatile(addr, priority);
    }

    /// Enable or disable `irq` for `context` (on QEMU `virt` hart 0 S-mode = context 1).
    pub unsafe fn set_enable(&self, context: usize, irq: u32, enabled: bool) {
        let word_idx = (irq as usize) / 32;
        let bit = 1u32 << ((irq as usize) % 32);
        let addr = (self.base
            + PLIC_ENABLE_BASE
            + context * PLIC_ENABLE_STRIDE
            + word_idx * 4) as *mut u32;
        let cur = read_volatile(addr);
        let next = if enabled { cur | bit } else { cur & !bit };
        write_volatile(addr, next);
    }

    /// Set priority threshold for `context` (0 = accept all priorities >= 1).
    pub unsafe fn set_threshold(&self, context: usize, threshold: u32) {
        let addr = (self.base
            + PLIC_CONTEXT_BASE
            + context * PLIC_CONTEXT_STRIDE
            + PLIC_THRESHOLD_OFF) as *mut u32;
        write_volatile(addr, threshold);
    }

    /// Claim the highest-priority pending interrupt for `context` (returns 0 if none).
    pub unsafe fn claim(&self, context: usize) -> u32 {
        let addr = (self.base
            + PLIC_CONTEXT_BASE
            + context * PLIC_CONTEXT_STRIDE
            + PLIC_CLAIM_OFF) as *const u32;
        read_volatile(addr)
    }

    /// Signal completion of `irq` for `context`.
    pub unsafe fn complete(&self, context: usize, irq: u32) {
        let addr = (self.base
            + PLIC_CONTEXT_BASE
            + context * PLIC_CONTEXT_STRIDE
            + PLIC_CLAIM_OFF) as *mut u32;
        write_volatile(addr, irq);
    }

    /// Check if `irq` is pending.
    pub unsafe fn is_pending(&self, irq: u32) -> bool {
        let word_idx = (irq as usize) / 32;
        let bit = 1u32 << ((irq as usize) % 32);
        let addr = (self.base + PLIC_PENDING_BASE + word_idx * 4) as *const u32;
        (read_volatile(addr) & bit) != 0
    }
}
