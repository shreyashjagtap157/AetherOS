//! `AetherOS` `#![no_std]` Watchdog & Fault-Containment Supervisor.
//!
//! Tracks per-domain heartbeat deadlines and triggers deterministic
//! containment actions (Restart, Isolate, `EscalateReset`) on deadline expiry.

#![no_std]
#![allow(missing_docs)]

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ContainmentAction {
    Healthy,
    RestartDomain,
    IsolateDomain,
    EscalateSystemReset,
}

#[derive(Copy, Clone, Debug)]
pub struct WatchdogSlot {
    pub domain_id: u64,
    pub timeout_ns: u64,
    pub last_pet_ns: u64,
    pub missed_count: u32,
    pub active: bool,
}

pub struct WatchdogTable<const N: usize> {
    slots: [WatchdogSlot; N],
}

impl<const N: usize> Default for WatchdogTable<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> WatchdogTable<N> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            slots: [WatchdogSlot {
                domain_id: 0,
                timeout_ns: 0,
                last_pet_ns: 0,
                missed_count: 0,
                active: false,
            }; N],
        }
    }

    pub fn register(&mut self, domain_id: u64, timeout_ns: u64, now_ns: u64) -> bool {
        for s in &mut self.slots {
            if !s.active {
                *s = WatchdogSlot {
                    domain_id,
                    timeout_ns,
                    last_pet_ns: now_ns,
                    missed_count: 0,
                    active: true,
                };
                return true;
            }
        }
        false
    }

    pub fn pet(&mut self, domain_id: u64, now_ns: u64) -> bool {
        for s in &mut self.slots {
            if s.active && s.domain_id == domain_id {
                s.last_pet_ns = now_ns;
                s.missed_count = 0;
                return true;
            }
        }
        false
    }

    pub fn check(&mut self, domain_id: u64, now_ns: u64) -> ContainmentAction {
        for s in &mut self.slots {
            if s.active && s.domain_id == domain_id {
                if now_ns.saturating_sub(s.last_pet_ns) <= s.timeout_ns {
                    return ContainmentAction::Healthy;
                }
                s.missed_count += 1;
                return match s.missed_count {
                    1 => ContainmentAction::RestartDomain,
                    2 => ContainmentAction::IsolateDomain,
                    _ => ContainmentAction::EscalateSystemReset,
                };
            }
        }
        ContainmentAction::Healthy
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn watchdog_escalates_on_missed_heartbeats() {
        let mut wd = WatchdogTable::<4>::new();
        assert!(wd.register(7, 100, 1000));
        assert_eq!(wd.check(7, 1050), ContainmentAction::Healthy);
        assert_eq!(wd.check(7, 1200), ContainmentAction::RestartDomain);
        assert_eq!(wd.check(7, 1300), ContainmentAction::IsolateDomain);
        assert_eq!(wd.check(7, 1400), ContainmentAction::EscalateSystemReset);
        assert!(wd.pet(7, 1500));
        assert_eq!(wd.check(7, 1550), ContainmentAction::Healthy);
    }
}
