//! `AetherOS` `#![no_std]` Power & Thermal Governance.
//!
//! Computes deterministic DVFS P-state and thermal throttling decisions
//! from temperature (millidegrees Celsius) and profile power budgets.

#![no_std]
#![allow(missing_docs)]

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ThermalAction {
    Nominal,
    ThrottleModerate,
    ThrottleSevere,
    EmergencyShutdown,
}

#[derive(Copy, Clone, Debug)]
pub struct ThermalPolicy {
    pub warn_mc: i32,
    pub critical_mc: i32,
    pub shutdown_mc: i32,
}

impl ThermalPolicy {
    #[must_use]
    pub const fn evaluate(&self, temp_mc: i32) -> ThermalAction {
        if temp_mc >= self.shutdown_mc {
            ThermalAction::EmergencyShutdown
        } else if temp_mc >= self.critical_mc {
            ThermalAction::ThrottleSevere
        } else if temp_mc >= self.warn_mc {
            ThermalAction::ThrottleModerate
        } else {
            ThermalAction::Nominal
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thermal_policy_escalates_deterministically() {
        let policy = ThermalPolicy {
            warn_mc: 75_000,
            critical_mc: 90_000,
            shutdown_mc: 105_000,
        };
        assert_eq!(policy.evaluate(50_000), ThermalAction::Nominal);
        assert_eq!(policy.evaluate(80_000), ThermalAction::ThrottleModerate);
        assert_eq!(policy.evaluate(95_000), ThermalAction::ThrottleSevere);
        assert_eq!(policy.evaluate(105_000), ThermalAction::EmergencyShutdown);
    }
}
