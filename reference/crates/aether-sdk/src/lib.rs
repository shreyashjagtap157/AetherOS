//! `AetherOS` Developer & Operator SDK.
//!
//! Provides capability-gated syscall wrappers, deterministic trace-span
//! profiling, and observability counters for native `AetherOS` applications
//! and system services.

#![no_std]
#![allow(missing_docs)]

use aether_runtime_abi::{SYS_TIME_NS, SYS_WRITE, SyscallError, SyscallResult, dispatch_syscall};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TraceSpan {
    pub span_id: u64,
    pub start_ns: u64,
    pub end_ns: u64,
}

impl TraceSpan {
    #[must_use]
    pub const fn duration_ns(&self) -> u64 {
        self.end_ns.saturating_sub(self.start_ns)
    }
}

pub fn sdk_write(rights: u64, len: u64) -> Result<SyscallResult, SyscallError> {
    dispatch_syscall(rights, SYS_WRITE, len, 0, 0, 0)
}

pub fn sdk_time_ns(rights: u64) -> Result<SyscallResult, SyscallError> {
    dispatch_syscall(rights, SYS_TIME_NS, 0, 0, 0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_runtime_abi::RIGHT_WRITE;

    #[test]
    fn sdk_wrappers_and_trace_span_work() {
        assert_eq!(sdk_write(RIGHT_WRITE, 64), Ok(SyscallResult { value: 64 }));
        assert_eq!(sdk_write(0, 64), Err(SyscallError::PermissionDenied));
        let span = TraceSpan {
            span_id: 1,
            start_ns: 1_000,
            end_ns: 2_500,
        };
        assert_eq!(span.duration_ns(), 1_500);
    }
}
