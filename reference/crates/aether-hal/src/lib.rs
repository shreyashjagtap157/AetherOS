//! `AetherOS` Multi-Architecture Hardware Abstraction Layer (HAL).
//!
//! Defines architecture-neutral contracts for MMU, Interrupts, Timers, and
//! Serial consoles across RISC-V 64, `x86_64`, and `AArch64`.

#![no_std]
#![allow(missing_docs)]

/// Supported CPU architectures.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Arch {
    RiscV64,
    X86_64,
    AArch64,
}

/// Architecture-neutral MMU contract.
pub trait MmuHal {
    fn arch(&self) -> Arch;
    fn page_size(&self) -> usize;
    fn max_asid(&self) -> u16;
}

/// Architecture-neutral Interrupt Controller contract.
pub trait InterruptHal {
    fn enable_irq(&mut self, irq: u32);
    fn disable_irq(&mut self, irq: u32);
    fn ack_irq(&mut self, irq: u32);
}

/// RISC-V 64 HAL descriptor (Sv39 + PLIC + CLINT).
pub struct RiscV64Hal;

impl MmuHal for RiscV64Hal {
    fn arch(&self) -> Arch {
        Arch::RiscV64
    }
    fn page_size(&self) -> usize {
        4096
    }
    fn max_asid(&self) -> u16 {
        u16::MAX
    }
}

/// `x86_64` HAL descriptor (4-level PML4 + APIC + HPET/TSC).
pub struct X86_64Hal;

impl MmuHal for X86_64Hal {
    fn arch(&self) -> Arch {
        Arch::X86_64
    }
    fn page_size(&self) -> usize {
        4096
    }
    fn max_asid(&self) -> u16 {
        4095 // 12-bit PCID
    }
}

/// `AArch64` HAL descriptor (4-level TTBR0/TTBR1 + `GICv3` + Generic Timer).
pub struct AArch64Hal;

impl MmuHal for AArch64Hal {
    fn arch(&self) -> Arch {
        Arch::AArch64
    }
    fn page_size(&self) -> usize {
        4096
    }
    fn max_asid(&self) -> u16 {
        u16::MAX
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_architectures_report_consistent_page_size() {
        let rv = RiscV64Hal;
        let x86 = X86_64Hal;
        let arm = AArch64Hal;
        assert_eq!(rv.arch(), Arch::RiscV64);
        assert_eq!(x86.arch(), Arch::X86_64);
        assert_eq!(arm.arch(), Arch::AArch64);
        assert_eq!(rv.page_size(), 4096);
        assert_eq!(x86.page_size(), 4096);
        assert_eq!(arm.page_size(), 4096);
        assert_eq!(x86.max_asid(), 4095);
    }
}
