//! `AetherOS` `#![no_std]` Virtualization & Guest-Domain Isolation.

#![no_std]
#![allow(missing_docs)]

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum VmExitReason {
    Ecall,
    MmioFault,
    TimerInterrupt,
    ExternalInterrupt,
}

#[derive(Copy, Clone, Debug)]
pub struct VcpuState {
    pub vcpu_id: u32,
    pub guest_satp: u64,
    pub pc: u64,
    pub running: bool,
}

impl VcpuState {
    #[must_use]
    pub const fn new(vcpu_id: u32, guest_satp: u64, entry_pc: u64) -> Self {
        Self {
            vcpu_id,
            guest_satp,
            pc: entry_pc,
            running: true,
        }
    }

    pub fn handle_exit(&mut self, reason: VmExitReason) -> bool {
        match reason {
            VmExitReason::Ecall => {
                self.pc = self.pc.wrapping_add(4);
                true
            }
            VmExitReason::TimerInterrupt | VmExitReason::ExternalInterrupt => true,
            VmExitReason::MmioFault => {
                self.running = false;
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vcpu_handles_ecall_and_fault_containment() {
        let mut vcpu = VcpuState::new(0, 0x8000_0000_0000_0001, 0x8020_0000);
        assert!(vcpu.handle_exit(VmExitReason::Ecall));
        assert_eq!(vcpu.pc, 0x8020_0004);
        assert!(!vcpu.handle_exit(VmExitReason::MmioFault));
        assert!(!vcpu.running);
    }
}
