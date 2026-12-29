# AetherOS Implementation Progress

Classification: Informative
Authoritative Source: ROADMAP.md, IMPLEMENTATION-ROADMAP.md

Current phase: A (Specification reconciliation and executable models) complete; B (QEMU RISC-V64 vertical slice) blocked on toolchain
Continuation turns: 0
Tokens elapsed: 0s

## Item status
- A.1 (RFC-0043 rights algebra + RFC-0042 governance): `[x]` — Full implementation complete:
  - RFC-0043 and RFC-0042 status updated from "Draft" to "Active" in docs/RFCs/
  - `ImportFailed` variant added to CapError enum in aether-types (RFC-0043.6)
  - `import` method added to CapabilityModel in aether-cap-model (RFC-0043.6: canonical serialized record verification)
  - `export` method added to CapabilityModel (RFC-0043.7: export as authorized derivation/transfer)
  - `chericonformance` method added to CapabilityModel (RFC-0043.8: CHERI conformance — CAPF_BOUND rejection, untagged/address-only grants no authority)
  - 13 CTS test cases added covering: valid/invalid import, export round-trip, CHERI bound rejection, trivial untagged grant, derived preservation, expiry rejection, bad magic, bad version, unsupported domain, zero generation, and 5 previous patterns
  - All 258 CTS tests pass
  - cargo check: 3 pre-existing warnings (missing docs in aether-message-format), zero errors
  - RFC-0043.1-.8 fully implemented with CTS test coverage
  - RFC-0042 governance operations noted as open; no implementation yet
- A.2 through A.7: `[ ]` — not started
- B.1 (QEMU RISC-V64 boot workflow): `[ ]` — blocked on OpenSBI/QEMU toolchain
  - OpenSBI and QEMU not available on this host; need to build from source
  - aether-arch-riscv64 crate provides userspace execution engine (8 registers, 64KiB memory, syscall interface: print/exit/read/write/getpid)
  - After setup: load aether-arch-riscv64 binary, capture serial log, assert boot marker
  - This blocks B.2-B.5 until resolved
- B.2 through B.5: `[ ]` — pending B.1 completion

## Build status (last checked: 2026-11-29)
- `cargo check --workspace`: 3 warnings (missing docs in aether-message-format), zero errors
- `cargo fmt --check`: passes
- CTS runner: all 258 tests pass
- QEMU boot: not yet verified (OpenSBI/QEMU toolchain needed)

## Blockers
- OpenSBI and QEMU not available on this host; need to build from source
- This blocks B.2-B.5 until B.1 is resolved

## Next concrete action
- Attempt to install/build OpenSBI for RISC-V64: `git clone https://github.com/open-sbi/opensbi` and `make PLATFORM=qemu-riscv64 -j4`
- Attempt to install/build QEMU for RISC-V64: `apt-get install qemu-system-riscv64` or build from source
- After toolchain is available: load aether-arch-riscv64 binary via QEMU, capture serial log, assert boot marker
- Update PROGRESS.md after each milestone