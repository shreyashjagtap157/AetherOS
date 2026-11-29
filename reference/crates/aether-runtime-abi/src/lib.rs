//! AetherOS `#![no_std]` Native Runtime ABI & Capability-Gated Syscall Dispatcher.
//!
//! Defines the canonical `ecall` / `syscall` / `svc` ABI numbers and enforces
//! capability-rights checks before kernel service dispatch.

#![no_std]
#![allow(missing_docs)]

pub const SYS_EXIT: u64 = 0;
pub const SYS_WRITE: u64 = 1;
pub const SYS_IPC_SEND: u64 = 2;
pub const SYS_IPC_RECV: u64 = 3;
pub const SYS_CAP_DERIVE: u64 = 4;
pub const SYS_MAP_PAGE: u64 = 5;
pub const SYS_TIME_NS: u64 = 6;

pub const RIGHT_READ: u64 = 1 << 0;
pub const RIGHT_WRITE: u64 = 1 << 1;
pub const RIGHT_EXEC: u64 = 1 << 2;
pub const RIGHT_IPC: u64 = 1 << 3;
pub const RIGHT_MAP: u64 = 1 << 4;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SyscallError {
    InvalidSyscall,
    PermissionDenied,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SyscallResult {
    pub value: u64,
}

/// Dispatch a syscall after verifying the caller's capability rights mask.
pub fn dispatch_syscall(
    rights: u64,
    syscall_nr: u64,
    arg0: u64,
    _arg1: u64,
) -> Result<SyscallResult, SyscallError> {
    match syscall_nr {
        SYS_EXIT | SYS_TIME_NS => Ok(SyscallResult { value: 0 }),
        SYS_WRITE => {
            if (rights & RIGHT_WRITE) == 0 {
                return Err(SyscallError::PermissionDenied);
            }
            Ok(SyscallResult { value: arg0 })
        }
        SYS_IPC_SEND | SYS_IPC_RECV => {
            if (rights & RIGHT_IPC) == 0 {
                return Err(SyscallError::PermissionDenied);
            }
            Ok(SyscallResult { value: 0 })
        }
        SYS_CAP_DERIVE => {
            if (rights & RIGHT_READ) == 0 {
                return Err(SyscallError::PermissionDenied);
            }
            Ok(SyscallResult {
                value: arg0 & rights,
            })
        }
        SYS_MAP_PAGE => {
            if (rights & RIGHT_MAP) == 0 {
                return Err(SyscallError::PermissionDenied);
            }
            Ok(SyscallResult { value: 0 })
        }
        _ => Err(SyscallError::InvalidSyscall),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syscall_enforces_capability_rights() {
        assert_eq!(
            dispatch_syscall(RIGHT_READ, SYS_WRITE, 10, 0),
            Err(SyscallError::PermissionDenied)
        );
        assert_eq!(
            dispatch_syscall(RIGHT_WRITE, SYS_WRITE, 10, 0),
            Ok(SyscallResult { value: 10 })
        );
        assert_eq!(
            dispatch_syscall(RIGHT_READ, SYS_IPC_SEND, 0, 0),
            Err(SyscallError::PermissionDenied)
        );
        assert_eq!(
            dispatch_syscall(RIGHT_IPC, SYS_IPC_SEND, 0, 0),
            Ok(SyscallResult { value: 0 })
        );
        assert_eq!(
            dispatch_syscall(0, 999, 0, 0),
            Err(SyscallError::InvalidSyscall)
        );
    }
}
