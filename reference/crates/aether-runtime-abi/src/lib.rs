//! Versioned native syscall ABI for AetherOS userspace.
//!
//! Defines the canonical syscall numbers, capability-rights checks, result
//! type, and ABI version that separate native ELF processes use when
//! transitioning from U-mode to the supervisor kernel via `ecall`.
//!
//! This crate is `#![no_std]` and pure: it is used both by host tests and by
//! the RISC-V kernel trap handler. It does not touch MMIO or CPU state.

#![no_std]
#![allow(missing_docs)]
#![allow(unsafe_code)]

/// The AetherOS native syscall ABI version.
///
/// Bumped whenever the syscall numbering, argument convention, error set, or
/// capability-rights model changes. The kernel and userspace must agree on
/// the version; a mismatch is a fatal load-time error.
pub const SYSCALL_ABI_VERSION: u64 = 1;

// ---------------------------------------------------------------------------
// Syscall numbers (a7 on RISC-V)
// ---------------------------------------------------------------------------

pub const SYS_EXIT: u64 = 0;
pub const SYS_WRITE: u64 = 1;
pub const SYS_READ: u64 = 2;
pub const SYS_IPC_SEND: u64 = 3;
pub const SYS_IPC_RECV: u64 = 4;
pub const SYS_CAP_DERIVE: u64 = 5;
pub const SYS_MAP_PAGE: u64 = 6;
pub const SYS_TIME_NS: u64 = 7;
pub const SYS_GETPID: u64 = 8;
pub const SYS_YIELD: u64 = 9;

// ---------------------------------------------------------------------------
// Capability rights bitmask
// ---------------------------------------------------------------------------

pub const RIGHT_READ: u64 = 1 << 0;
pub const RIGHT_WRITE: u64 = 1 << 1;
pub const RIGHT_EXEC: u64 = 1 << 2;
pub const RIGHT_IPC: u64 = 1 << 3;
pub const RIGHT_MAP: u64 = 1 << 4;
pub const RIGHT_TIME: u64 = 1 << 5;
pub const RIGHT_PROC: u64 = 1 << 6;

// ---------------------------------------------------------------------------
// Errors and results
// ---------------------------------------------------------------------------

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SyscallError {
    InvalidSyscall,
    PermissionDenied,
    InvalidArgument,
    Faulted,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SyscallResult {
    pub value: u64,
}

/// Dispatch a syscall after verifying the caller's capability rights mask.
///
/// `syscall_nr` is the syscall number; `arg0..arg3` are the first four
/// arguments. Returns the syscall result or an error. Unknown syscalls and
/// insufficient rights are both reported; callers must treat `PermissionDenied`
/// as an enforcement boundary, not a retryable condition.
pub fn dispatch_syscall(
    rights: u64,
    syscall_nr: u64,
    arg0: u64,
    _arg1: u64,
    _arg2: u64,
    _arg3: u64,
) -> Result<SyscallResult, SyscallError> {
    let requires = |needed: u64| {
        if (rights & needed) != needed {
            return Err(SyscallError::PermissionDenied);
        }
        Ok(())
    };

    match syscall_nr {
        SYS_EXIT => Ok(SyscallResult { value: arg0 }),
        SYS_TIME_NS => {
            requires(RIGHT_TIME)?;
            Ok(SyscallResult { value: 0 })
        }
        SYS_GETPID => {
            requires(RIGHT_PROC)?;
            Ok(SyscallResult { value: arg0 })
        }
        SYS_YIELD => {
            requires(RIGHT_PROC)?;
            Ok(SyscallResult { value: 0 })
        }
        SYS_WRITE => {
            requires(RIGHT_WRITE)?;
            Ok(SyscallResult { value: arg0 })
        }
        SYS_READ => {
            requires(RIGHT_READ)?;
            Ok(SyscallResult { value: arg0 })
        }
        SYS_IPC_SEND | SYS_IPC_RECV => {
            requires(RIGHT_IPC)?;
            Ok(SyscallResult { value: 0 })
        }
        SYS_CAP_DERIVE => {
            requires(RIGHT_READ)?;
            Ok(SyscallResult {
                value: arg0 & rights,
            })
        }
        SYS_MAP_PAGE => {
            requires(RIGHT_MAP)?;
            Ok(SyscallResult { value: 0 })
        }
        _ => Err(SyscallError::InvalidSyscall),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_version_is_stable() {
        assert_eq!(SYSCALL_ABI_VERSION, 1);
    }

    #[test]
    fn syscall_enforces_capability_rights() {
        assert_eq!(
            dispatch_syscall(RIGHT_READ, SYS_WRITE, 10, 0, 0, 0),
            Err(SyscallError::PermissionDenied)
        );
        assert_eq!(
            dispatch_syscall(RIGHT_WRITE, SYS_WRITE, 10, 0, 0, 0),
            Ok(SyscallResult { value: 10 })
        );
        assert_eq!(
            dispatch_syscall(RIGHT_READ, SYS_IPC_SEND, 0, 0, 0, 0),
            Err(SyscallError::PermissionDenied)
        );
        assert_eq!(
            dispatch_syscall(RIGHT_IPC, SYS_IPC_SEND, 0, 0, 0, 0),
            Ok(SyscallResult { value: 0 })
        );
        assert_eq!(
            dispatch_syscall(0, 999, 0, 0, 0, 0),
            Err(SyscallError::InvalidSyscall)
        );
    }

    #[test]
    fn exit_and_getpid_are_versioned() {
        assert_eq!(SYS_EXIT, 0);
        assert_eq!(SYS_GETPID, 8);
        assert_eq!(
            dispatch_syscall(RIGHT_PROC, SYS_GETPID, 42, 0, 0, 0),
            Ok(SyscallResult { value: 42 })
        );
    }
}
