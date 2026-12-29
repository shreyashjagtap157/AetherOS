Classification: Operational
Authoritative Source: docs/Platform-Architecture-Specification-v1.1.md

# AetherOS — Full OS Target & Dependency-Ordered Work Graph

**Status:** ACTIVE  
**Scope:** Complete, coherent, general-purpose AetherOS across Desktop, Laptop, Tablet, Foldable, Mobile, Server, and Embedded profiles.  
**Initial Reference Target:** RISC-V64 (`riscv64gc-unknown-none-elf`) on QEMU `virt`, expanding to `x86_64` and `aarch64`.

## 1. Dependency-Ordered Work Graph

### Tier 0: Baseline & Tooling Gate (Completed / Active)
- **T0.1** Fix documentation authority/RFC validators and workspace unit tests (`check.sh` parity). *(Done on local `main`)*
- **T0.2** Establish local QEMU RISC-V64 execution (`qemu-system-riscv64`) for boot & integration qualification.

### Tier 1: Core Kernel, Memory, Interrupts, & Userland Isolation (RISC-V64)
- **T1.1** Device Tree (FDT) parser & dynamic hardware discovery. *(Implemented in `aether-arch-riscv64`)*
- **T1.2** Sv39 virtual memory & per-process `satp` ASID switching. *(Implemented & host-tested in `aether-sv39-mmu` + wired into `aether-arch-riscv64`)*
- **T1.3** Trap/interrupt handling (CLINT timer, PLIC external IRQs) & preemptive scheduler. *(PLIC `claim`/`complete` wired into `trap_handler`)*
- **T1.4** Protected U-mode user processes, syscall ABI (`ecall`), & capability-gated IPC endpoints. *(Per-process `userland_aspace` wired to `TASKS[1].satp`)*
- **T1.5** Timekeeping, watchdogs, fault containment, & power/thermal governance hooks.

### Tier 2: Platform Drivers, Storage, & Full Networking
- **T2.1** VirtIO-MMIO / PCIe transport discovery from FDT + DMA/IOMMU capability gating.
- **T2.2** Real `virtio-blk` driver + persistent object/POSIX filesystem + snapshots + encryption.
- **T2.3** Real `virtio-net` driver (RX/TX virtqueues, link/MAC, interrupt/poll) + Ethernet/ARP/IPv4/DHCP/DNS/UDP/TCP/socket stack.
- **T2.4** `virtio-gpu` framebuffer/2D/3D, `virtio-input` (keyboard/mouse/touch), & `virtio-snd` audio drivers.

### Tier 3: System Software, Security, & Reliability
- **T3.1** Native runtime/ABI, dynamic loader, & standard library (`libaether`).
- **T3.2** Service manager, capability-based identity/access control, & cryptographic/audit subsystem. *(`aether-crypto` SHA-256/HMAC-SHA256 implemented, tested, & wired for measured boot)*
- **T3.3** A/B transactional update, rollback, & recovery environment.
- **T3.4** Live-media boot + interactive/scripted target-disk installer with persistence verification. *(`aether-installer` disposable-image A/B layout & verification implemented & tested)*

### Tier 4: User-Facing Experience & Multi-Profile UX
- **T4.1** Compositor & Windowing (Visual, Semantic, & Input Graphs). *(`aether-compositor` implemented & tested across all 7 profiles)*
- **T4.2** Shell, Settings, Accessibility, Localization, & native Application Framework.
- **T4.3** Multi-profile adaptation (Desktop, Laptop, Tablet, Foldable, Mobile, Server, Embedded).

### Tier 5: Multi-Arch, Developer/Operator, & Assurance
- **T5.1** `x86_64` and `aarch64` HAL ports. *(`aether-hal` traits & `RiscV64Hal`/`X86_64Hal`/`AArch64Hal` implemented & tested)*
- **T5.2** SDK, debugger, tracer, profiler, & observability tools.
- **T5.3** Fuzzing, property/adversarial tests, benchmarks, reproducible builds, SBOM, & signing. *(`docs/tools/generate-sbom.py` -> `docs/generated/sbom.cdx.json`)*
