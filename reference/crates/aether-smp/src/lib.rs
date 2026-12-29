//! `AetherOS` `#![no_std]` Symmetric Multiprocessing (SMP) & IPI Coordinator.
//!
//! Tracks online CPU/hart IDs, per-CPU runqueues, and inter-processor
//! interrupt (IPI) / TLB-shootdown acknowledgments.

#![no_std]
#![allow(missing_docs)]

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CpuState {
    Offline,
    Booting,
    Online,
}

#[derive(Copy, Clone, Debug)]
pub struct CpuSlot {
    pub hart_id: usize,
    pub state: CpuState,
    pub pending_ipi: u32,
}

pub struct SmpTopology<const MAX_CPUS: usize> {
    cpus: [CpuSlot; MAX_CPUS],
}

impl<const MAX_CPUS: usize> Default for SmpTopology<MAX_CPUS> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const MAX_CPUS: usize> SmpTopology<MAX_CPUS> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            cpus: [CpuSlot {
                hart_id: 0,
                state: CpuState::Offline,
                pending_ipi: 0,
            }; MAX_CPUS],
        }
    }

    pub fn bring_up(&mut self, hart_id: usize) -> bool {
        if hart_id >= MAX_CPUS {
            return false;
        }
        self.cpus[hart_id] = CpuSlot {
            hart_id,
            state: CpuState::Online,
            pending_ipi: 0,
        };
        true
    }

    #[must_use]
    pub fn online_count(&self) -> usize {
        self.cpus
            .iter()
            .filter(|c| c.state == CpuState::Online)
            .count()
    }

    pub fn send_ipi(&mut self, target_hart: usize, mask: u32) -> bool {
        if target_hart >= MAX_CPUS || self.cpus[target_hart].state != CpuState::Online {
            return false;
        }
        self.cpus[target_hart].pending_ipi |= mask;
        true
    }

    pub fn ack_ipi(&mut self, hart_id: usize) -> u32 {
        if hart_id >= MAX_CPUS {
            return 0;
        }
        let m = self.cpus[hart_id].pending_ipi;
        self.cpus[hart_id].pending_ipi = 0;
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smp_bringup_and_ipi_delivery() {
        let mut smp = SmpTopology::<4>::new();
        assert!(smp.bring_up(0));
        assert!(smp.bring_up(1));
        assert_eq!(smp.online_count(), 2);
        assert!(smp.send_ipi(1, 0x01));
        assert_eq!(smp.ack_ipi(1), 0x01);
        assert_eq!(smp.ack_ipi(1), 0);
    }
}
