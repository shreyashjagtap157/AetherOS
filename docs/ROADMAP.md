# AetherOS Implementation Roadmap — Checked Status

Classification: Informative
Authoritative Source: IMPLEMENTATION-ROADMAP.md

Legend: `[ ]` = pending, `[x]` = done, `(O)` = optional, `⚠` = blocked

---

## Phase A — Specification reconciliation and executable models
- [ ] A.1: Accept RFC-0043 rights algebra and RFC-0042 update/rollback governance
- [ ] A.2: Resolve canonical-versus-live capability representations and CHERI semantic orthogonality
- [ ] A.3: Approve compatibility tiers and product non-goals
- [ ] A.4: Complete the UASA–AetherOS interface contracts; obtain and independently reproduce underlying UASA implementation evidence
- [ ] A.5: Build executable host models of capability derivation/revocation, composition, transaction/audit commitment, outbox effects, scheduler states, and failure semantics
- [ ] A.6: Build the CTS runner (completed: 258 CTS cases, all pass)
- [ ] A.7: Establish reproducible toolchains, threat model, TCB budget, ABI evolution policy, benchmark protocol, unsafe-code policy, and supply-chain controls

## Phase B — QEMU RISC-V64 vertical slice
- [ ] B.1: OpenSBI/QEMU boot, minimal executor, physical/page allocation, Sv39 address spaces, traps/timer
- [ ] B.2: Compact capability spaces, one IPC path, one isolated component, UART
- [ ] B.3: Virtio-block, append-only transactional state prototype, batched audit commitment, outbox recovery
- [ ] B.4: Deterministic test harness, crash/fault injection, reproducible boot
- [ ] B.5: Exit gate: unauthorized operations fail; one component can be killed and restarted; transaction recovery passes every injected crash point; hot-path budgets measured

## Phase C — Usable reference system
- [ ] C.1: SMP, scheduling, timers, capability revocation, resource accounting
- [ ] C.2: Virtio-net/input/GPU, user-space network stack, package/image composition
- [ ] C.3: Signed A/B update and rollback, native C and Rust SDKs, WebAssembly Component/WASI runtime
- [ ] C.4: Observability, debugger support, initial storage provider selected after UASA review
- [ ] C.5: Exit gate: self-hosted or hermetic application builds, 30-day stress run, recovery and update campaigns, fuzzing, independent security review, published performance/TCB/footprint results

## Phase D — Deployment ports and hardware
- [ ] D.1: Port to QEMU x86-64 and AArch64, then one documented physical platform
- [ ] D.2: UEFI/ACPI as needed, PCIe, MSI/MSI-X, IOMMU, NVMe, USB xHCI, selected network devices
- [ ] D.3: Firmware framebuffer, eventually selected GPUs; every driver isolated where feasible
- [ ] D.4: Exit gate: cross-architecture semantic CTS, suspend/resume where claimed, DMA isolation tests, hardware fault campaigns, published hardware compatibility list, stable update/recovery across all reference devices

## Phase E — Compatibility products
- [ ] E.1: Linux guest/virtio integration, OCI workloads in Linux micro-VMs, POSIX source profile
- [ ] E.2: Windows guest integration, selected Win32 personality support, Android guest/framework integration
- [ ] E.3: Driver VMs, broader graphics and audio; each result recorded at C0–C9 from COMPATIBILITY-STRATEGY.md
- [ ] E.4: Exit gate: each application family, ABI version, or guest configuration has its own supported-product gate (compatibility is permanently ongoing)

## Phase F — Enterprise and assurance expansion
- [ ] F.1: Fleet management, HA/recovery, key lifecycle, audit export, backup/restore, compliance evidence
- [ ] F.2: LTS branches, certification profiles, performance engineering, proof expansion, red-team exercises
- [ ] F.3: Support operations, vendor qualification; formal verification prioritizes semantic models and smallest security-critical implementation surfaces
- [ ] F.4: Exit gate: none globally; each claim covers every excluded compiler, firmware, device, service, and hardware assumption

## Phase G — Experimental future providers
- [ ] G.1: CHERI/native capabilities, CXL, confidential computing, DPU, FPGA, tensor, quantum, neuromorphic, photonic providers in isolated research tracks
- [ ] G.2: Promotion requires hardware access, failure semantics, security analysis, CTS, benchmarks, maintainer ownership, and rollback/fallback

## Phase H — Staffing and economic reality
- [ ] H.1: Initial credible core team needs: kernel/architecture, Rust and low-level systems, formal methods, storage, security, toolchain, test/release, documentation expertise
- [ ] H.2: Broader compatibility and hardware require dedicated driver, graphics, virtualization, networking, filesystems, developer-experience, legal/compliance, SRE, and partner teams
- [ ] H.3: Cost models include long-term maintenance, security response, CI hardware labs, proof repair, and documentation

## Phase I — AI-native operation validation
- [ ] I.1: AI request "Inspect the failing test, fix the implementation, run the tests, commit" exercises identity/session, manifest, capability derivation, scope/policy, capability mediation, execution, audit, revocation/recovery, verifiable result
- [ ] I.2: Machine-readable authority provenance graph for every AI operation answering "Why was this AI allowed to perform this exact operation?"
- [ ] I.3: Three-level AI control hierarchy: Tier 1 (native semantic control), Tier 2 (compatibility/API automation), Tier 3 (UI/vision automation)
- [ ] I.4: End state: computer directly operable by machine intelligence through native semantic interfaces, but intelligence never becomes the authority

## Phase J — Completion and release
- [ ] J.1: Full integration qualification, stable release, all roadmap targets qualified
- [ ] J.2: Final SBOM, signing, supply-chain integrity verification, benchmark suite (compile time, runtime, size, memory)
- [ ] J.3: Exit gate: AetherOS really boots in QEMU (riscv64 first, then every roadmap target) and runs self-test and end-to-end scenarios; a script asserts the serial log

---
*Optional items dispositioned with rationale are marked (O) and documented in the phase rationale.*