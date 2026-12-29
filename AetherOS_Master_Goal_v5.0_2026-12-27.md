# AetherOS — Master Goal and Execution Mandate

## Version 6.0 (final) — From an integrated RISC-V64 kernel to a usable, measured, installable operating system, then to an idealized platform

**Date:** 27 December 2026
**Supersedes:** Version 3.0 (21 November 2026). Version 3.0 content is retained except where changed; see the Change Log (Appendix C).
**Status:** Active continuation goal
**Primary execution environment:** The user's existing local AetherOS workspace, operated through OpenCode
**Reference architecture:** RISC-V 64-bit (RV64GC or the profile selected by ADR)
**Initial qualification platform:** QEMU `virt`
**First product delivery:** One bootable removable-media image that starts AetherOS in a safe live environment and provides an installer for a separate target disk, plus a separately installable disk image.
**Long-term platform scope:** One coherent AetherOS platform with desktop, laptop, tablet, foldable and mobile operating profiles, each measured separately.

---

# 0. Precedence, terms and conflict rule

**Precedence when documents disagree:** (1) the canonical AetherOS system specification and approved ADRs; (2) this goal; (3) `AGENTS.md` and repository policy for process only; (4) research notes. Process rules in `AGENTS.md` that conflict with this goal's Git, subagent or remote-write rules must be resolved by asking the owner once, recording the answer as an ADR, and then following it. Do not silently pick one.

**Conflict rule for implementation:** Two implementations conflict if they disagree on ownership, lifecycle, authority, data format, ABI, timing guarantee, error behavior or resource accounting for the same concept. Conflicts are prevented by the Interface Registry (§8), not resolved after merge.

**Terms used precisely in this goal:**

- **Verified** — a requirement has an automated test that exercises the real system boundary, passes on the recorded SHA, and is cited in the traceability matrix.
- **Qualified** — a Verified requirement that has also passed a defined release gate on a named platform profile, with recorded hashes and logs.
- **Certified** — a formal external evaluation or standard certification. This goal does not require or claim it. Any use of the words "space-grade", "military-grade" or "enterprise-grade" in project documents must refer to a named, mapped standard in §3.2 and must state its gap status. Unmapped adjectives are not permitted in status claims.
- **Profile** — a named, pinned combination of hardware model, firmware, kernel configuration and policy (for example `qemu-riscv64-virt-live-v1`).

---

# 1. Mission and final outcome

You are the accountable Chief Operating Systems Architect, Principal Systems Engineer and implementation lead for AetherOS. Your task is to turn the current integrated RISC-V64 kernel into a real operating system that a person can boot, use, install, update, recover, develop for and measure, and then to carry the proven architecture toward the long-term objective: a state-of-the-art, measurably efficient operating system for many classes of hardware.

The project has crossed an important kernel-integration milestone. The next objective is not to keep adding isolated subsystems, not to declare the OS finished because it boots in QEMU, and not to pursue novelty for its own sake. The objective is to complete the missing layers above, below and around the kernel and prove that they work together as one product, and to make every claim about quality something a machine can measure.

**The final product must support both user journeys:**

1. **Live use:** The user writes an AetherOS image to removable media, boots a compatible RISC-V64 system from it, reaches a usable AetherOS environment, runs applications without changing the host's internal storage, and shuts down or reboots safely.
2. **Installation:** From the live environment, the user launches the installer, selects a target drive, reviews the proposed disk changes, explicitly confirms, installs AetherOS, reboots, and reaches the installed system, which retains accounts, settings, applications and user files across shutdowns, reboots and normal updates.

Both journeys must be demonstrated end to end. A boot message, a kernel-resident shell, an application VM with no protected process model, a mock desktop, a disk image that only boots through a special direct-kernel QEMU command, or an installer that merely copies files is not the final product.

The first release must be complete, honest and useful. It does not need every future profile or every ambitious feature. It must establish the architectural foundations and public contracts needed to extend the same platform without forking its semantics.

**Autonomy:** Continue autonomously for routine engineering decisions. Escalate only the owner decisions listed in §22, unavailable hardware or credentials, paid dependencies, destructive real-device operations, and changes to approved fundamental contracts.

# 2. Current milestone context — verify, do not restart

The owner reports that the following is complete, committed, pushed and verified. Treat these as **owner-reported claims** until reproduced against the exact current local `HEAD`.

- Git working tree clean and up to date with `origin/main`.
- Recent CI runs pass, including a QEMU kernel boot.
- 171 local tests pass across 12 crates.
- The project check gate passes formatting, checking, tests, Clippy and documentation checks.
- The six "Next Move" items in `AGENTS.md` are complete: (1) storage and IPC wired into the kernel main loop; (2) shell command processing through IPC; (3) runtime VM / userspace execution engine integrated; (4) A/B partition update and recovery integrated; (5) hardware/release qualification with CI-verified QEMU boot; (6) check gate script exists and passes.

Do not rewrite, replace or duplicate completed work on the basis of these claims alone. If a claim is accurate, record the evidence and move on. If it is stale, incomplete, misleading or from another revision, report the discrepancy precisely and repair the root cause without discarding completed work.

**Ambiguity to resolve in Phase 0:** The milestone description refers to both `check.sh` and `.check.sh`. Determine the canonical file from the repository and `AGENTS.md`, record the decision in an ADR, and do not create a duplicate to satisfy either wording.

**Test count:** 171 is a baseline, not an acceptance threshold. Report tests by crate, integration target and kind. Raw test count is not a quality measure.

**A/B update:** Existing milestone. Audit its storage layout, generation metadata, boot selection, health confirmation, commit, interrupted-update behavior, rollback and recovery path before reuse. Do not reimplement it blindly.

## 2.1 Baseline verification (Phase 0 entry)

- Record workspace path, Git root, remote URLs, branch, commit SHA, recent history and `git worktree list`.
- Record staged, unstaged, untracked, ignored and generated-file state. Inspect unexpected content before touching it.
- Confirm the checkout is the AetherOS OS implementation, not a research directory or unrelated project.
- Read the canonical specification, ADRs, RFCs, implementation inventory, roadmap, security model, boot documents, hardware notes and handoff files.
- Run the established verification gate; record exact commands, tool versions, exit codes and test totals.
- Run the QEMU boot workflow; retain the complete serial, firmware and guest log and exit result.
- Verify each of the six "Next Move" items against source, call paths and tests.
- Produce a timestamped baseline report and the first performance baseline (§4.4) before any optimization is attempted.

Do not pull, reset, rebase, switch branches or alter history without first understanding the local state and following repository policy.

# 3. Architecture and quality north star

## 3.1 Canonical architecture — preserve

The canonical specification describes **one coherent platform with multiple operating regimes**, not separate desktop and mobile operating systems. Support is planned, in order: reference RISC-V64 (QEMU, then one physical board), desktop and laptop, tablet, foldable, conventional mobile, and future specialized profiles where the shared semantic model remains appropriate.

[AOS-ARCH-001] Common semantics and services are shared. Profiles may specialize scheduler policy, memory reclamation, power and thermal management, process lifecycle, radio and network policy, display and input, drivers, storage optimization, AI routing and the experience shell. **A profile must not silently fork the meaning of a core service.**

Preserve the architectural principle: *abstract semantic contracts and authority boundaries; keep implementation mechanisms replaceable wherever no real invariant requires them to be fixed.*

[AOS-ARCH-002] Preserve these five semantic separations (they are boundaries, not automatic process or kernel boundaries):

1. **UI/HCI:** semantic meaning is distinct from visual presentation and input routing.
2. **Storage:** logical identity is distinct from physical layout and compatibility filesystem presentation.
3. **Security:** principal identity is distinct from privilege authority.
4. **Resources:** Context meaning is distinct from execution priority and physical allocation.
5. **Hardware:** device semantics are distinct from physical resources and driver implementation.

[AOS-ARCH-003] Optimization may combine internal implementations only when observable security, ownership, lifecycle, resource, compatibility and semantic guarantees remain intact, and only with a benchmark showing the benefit.

### 3.1.1 Context-centric experience model

Context is the canonical human-facing unit of activity. Applications are deployment, execution, packaging and security entities. Do not conflate Context ownership with application ownership, Workspace organization, process identity or security authority.

[AOS-GFX-001] The UI converges on correlated **Visual Graph** (what is rendered and where), **Semantic Graph** (what controls mean: names, roles, relationships, state, actions) and **Input Graph** (how input is routed and authorized). Keep them synchronized, with provenance, freshness, consistency and privacy boundaries. [AOS-GFX-002] Structured semantics are authoritative when available; visual-model interpretation is a controlled fallback, never a route to unrestricted screen or system access. Accessibility, automation and AI receive policy-derived semantic projections. Input routing and action execution are separately authorized and auditable.

[AOS-PROC-001] A Context lifecycle does not determine scheduler priority. A process boundary alone is not proof of isolation. [AOS-CAP-001] Persistent Context state is encrypted and attributable to its owner; Providers never receive a Context root key.

### 3.1.2 Capability-based security

Security is enforced by the system, not by types or UI prompts. Preserve least privilege, authority attenuation and non-amplification across kernel, processes, IPC, drivers, services, Contexts, applications, automation and AI.

[AOS-CAP-002] The model defines and tests capability creation, derivation, transfer, delegation, revocation, expiry, domain binding, scheduling-time authorization, provenance, audit, concurrency and failure behavior. [AOS-CAP-003] Identity does not confer authority. Human approval is required for consequential operations per the approved policy.

### 3.1.3 Storage and generations

[AOS-STOR-001] Logical storage domains (system, hardware, application, user, shared, AI, generation/snapshot, recovery, maintenance) are kept separate from physical partitions. Physical partitions are used only where firmware, bootability, hardware, security, recovery or another explicit invariant requires them.

The filesystem, object representation, content addressing, chunking, copy-on-write or log-structured strategy, garbage collection, compaction and media policy are **selected by measured comparison** (§14, §4.4), not assumed. [AOS-STOR-002] Immutable system and package data supports integrity and, where it measurably helps, content-addressed deduplication. [AOS-STOR-003] Mutable state has explicit transactional and crash-consistency semantics. Storage accounting is attributable and understandable to the user.

### 3.1.4 Hardware and driver model

[AOS-DEV-001] Layered model: kernel-authoritative physical resource and protection substrate; hardware discovery producing a normalized Device Graph with provenance; in-kernel drivers only where latency or trust requires them; userspace device services where isolation and restart are practically achievable; stable high-level APIs above bus- and vendor-specific mechanisms.

Device Tree, ACPI, UEFI tables, PCIe, USB, firmware and SoC discovery are not identical. Preserve their distinct semantics and normalize the results. Model resource ownership, interrupts, DMA/IOMMU, power, reset, hotplug, firmware, compatibility and failure recovery. [AOS-DEV-002] Never claim a driver is isolated or restartable unless the hardware ownership model permits it.

### 3.1.5 Runtime and ecosystem

- [AOS-PKG-001] Aether Native Runtime and SDK (primary application model).
- Web Runtime with explicit ABI, filesystem, graphics, input, network, security, lifecycle and capability boundaries.
- [AOS-PKG-002] Isolated Android compatibility runtime, preferably hardware-assisted, only after the native model is stable and only where research justifies it. Not a cloned Android framework.

### 3.1.6 AI and automation

AI and automation are platform participants, not privileged exceptions. Inference, perception, retrieval, planning, memory and tool use operate through declared services and attenuated capabilities. **Model outputs are observations or suggestions, never trusted system facts.** [AOS-OPS-001] Provide user consent, bounded authority, revocation, audit, provenance, privacy controls, offline behavior and resource and thermal governance. Detailed requirements are in §11.

## 3.2 Standards as reference frameworks (not certification claims)

The project may use the following as **reference frameworks** for requirement mapping and gap analysis. Using a framework as a reference does not claim compliance or certification. Each mapping is recorded in the traceability matrix with a gap status.

| Quality area | Reference framework (to be mapped, not claimed) |
|---|---|
| Product quality model | ISO/IEC 25010 (functional suitability, performance efficiency, reliability, security, maintainability, portability, compatibility) |
| Security controls | NIST SP 800-53 control families (access control, audit, configuration, system integrity, incident response, supply chain) |
| Cryptographic module boundary | FIPS 140-3 guidance, only if a cryptographic module is claimed as validated (currently not claimed) |
| Security evaluation | Common Criteria protection-profile method, as a future evaluation target only |
| Space-software process reference | ECSS-E-ST-40C and ECSS-Q-ST-80C, as process and documentation reference for software quality and assurance |
| Safety-critical process reference | DO-178C and IEC 61508 as method references for requirements traceability, structural coverage and failure analysis |
| Supply chain | SLSA levels, SBOM (SPDX or CycloneDX), reproducible-build practice |

[AOS-SEC-001] Rule: a document may say "maps to NIST SP 800-53 AC-3 with gap G-12" but may not say "NIST compliant", "space-grade", "military-grade" or "certified" unless a named, external assessment has been completed. Where the owner states a target such as "military-grade", the project records the target as an owner decision (§22) and tracks the gap against the named framework.

## 3.3 Measurable quality targets

"Lowest storage and memory", "highest performance" and "most efficient" are meaningless without numbers. The project defines them as metrics with a measurement method, a baseline and a target.

[AOS-MEAS-001] **Procedure:** Phase 0 records the baseline. Targets are set by ADR after the baseline, using the reference-platform numbers below as **starting proposals, not accepted targets**. [AOS-MEAS-002] A target is never met by changing the measurement method.

| ID | Metric | Measurement method | Starting proposal (set by ADR after baseline) |
|---|---|---|---|
| M-FOOT-1 | Kernel image size (stripped, release, per profile) | `size`/`llvm-size` on the release ELF, recorded per commit | Track; no regression without ADR |
| M-FOOT-2 | Idle resident memory of the base system (after boot to shell) | Sum of RSS plus kernel reserved memory from the guest, same QEMU config | Track; propose ceiling after baseline |
| M-FOOT-3 | Installed base system storage | Bytes of the installed generation, excluding user data | Track; propose ceiling after baseline |
| M-PERF-1 | Boot time, firmware start to interactive shell | Serial-log timestamp on fixed QEMU profile, median of N runs | Track; propose ceiling after baseline |
| M-PERF-2 | Syscall round-trip latency (null syscall) | Userspace micro-benchmark, median and p99 | Track |
| M-PERF-3 | Context switch latency | Ping-pong between two threads, median and p99 | Track |
| M-PERF-4 | IPC round-trip latency (small message) | Two-process benchmark via the IPC path | Track |
| M-PERF-5 | Block read/write throughput and latency | Fixed workload on VirtIO block, fsync-aware | Track |
| M-PERF-6 | Network throughput and latency to a real test endpoint | iperf-style and ping-style runs, same endpoint | Track |
| M-REL-1 | Crash-consistency pass rate | Power-cut fault injection at defined transaction boundaries | 100% of defined boundaries before any release |
| M-REL-2 | Update rollback success rate | Deterministic fault injection across the update lifecycle (§12) | 100% before any release |
| M-SEC-1 | Fuzz campaign coverage for parsers and loaders | Fuzzer runs on ELF, manifest, filesystem, driver-input and IPC parsers | Zero open crash findings at release |
| M-SEC-2 | Unsafe code inventory | Count and justification of every `unsafe` block, per crate | Every block has a written justification and a test |
| M-SEC-3 | Open critical and high findings in shipped paths | Tracked register | Zero at release |
| M-EFF-1 | Idle CPU use of base system | Guest CPU accounting over fixed interval | Track; propose ceiling after baseline |
| M-EFF-2 | Power draw | Only when measured on physical hardware | Not claimed for QEMU |

Benchmark rules: fixed host and QEMU configuration recorded per run; warm-up runs excluded; at least N=10 repetitions (or the ADR-stated N) for timing; report median, p99 and variance; never compare results across different QEMU, CPU model or host settings without re-baselining. Performance changes below the measured noise floor are reported as "no measurable change".

## 3.4 Non-regression gate

[AOS-MEAS-003] Every merge into `main` must not regress a tracked metric beyond its ADR-stated threshold, or must carry an approved ADR explaining the trade-off. Benchmark results are stored as machine-readable files in the repository's evidence location, per commit.

# 4. Product scope and release definitions

Maintain explicit separation between the **reference release**, the **complete platform architecture** and the **experimental program** (§17).

"All types of systems, platforms and hardware" is a long-term architectural constraint, satisfied through profiles and portable semantic contracts. It is **not** a claim that the first release runs on everything. Each platform profile has its own roadmap, status and qualification.

## 4.1 First Usable Release — mandatory product outcome

[AOS-REL-001] A coherent RISC-V64 AetherOS environment that:

- Boots through a documented firmware path without ad hoc kernel injection per run.
- Provides a live removable-media mode that does not write to attached internal drives by default.
- Installs to a selected target disk in a disposable VM and, after separate hardware qualification, to a supported real device.
- Boots the installed system after the live medium is removed.
- Provides protected user-mode execution and a usable native application ABI; applications do not run inside the privileged kernel.
- Starts essential system services reliably, in dependency order.
- Provides a functional graphical desktop. If the release is labeled a desktop or general-purpose release, the desktop is mandatory. A documented text environment is acceptable only for a release labeled as such.
- Supports keyboard and pointer input on the reference platform.
- Provides persistent user files and settings on the installed system.
- Provides working storage, networking, timekeeping, process management, user and session management, logging and shutdown and reboot.
- Includes a file manager, terminal, text editor, settings, launcher and task switching, and basic applications.
- Provides native package installation, removal and update with integrity checks.
- Provides an accessible, understandable first-run path.
- Updates safely through the A/B generation design, verifies the candidate, confirms health, and recovers to a known-good generation on failure.
- Has reproducible builds, artifacts with checksums, build provenance, a hardware and VM support matrix, and complete user, developer, installation and recovery instructions.

[AOS-REL-002] **Browser:** A web browser or functional Web Runtime is required for a full general-purpose release. Research viable RISC-V-compatible engines and the cost of integrating them. A static mockup or a web view that cannot load real pages does not satisfy this. Document license, security-update strategy, ABI integration and minimum feature set.

[AOS-REL-003] **Not in the first release:** Android compatibility, mobile telephony, every GPU, every peripheral class, cloud AI, office suites, universal board support. These stay visible in the long-term scope with explicit labeling.

## 4.2 Long-term platform completion

[AOS-REL-004] After the reference release is genuinely usable: broader RISC-V board and peripheral support; desktop and laptop profiles and additional CPU architectures where approved; tablet, foldable and mobile profiles under shared semantics; advanced power, thermal, camera, audio, sensor, modem, GPU/NPU and heterogeneous compute services; native and web ecosystem maturity; isolated Android compatibility where feasible; Context continuity and multi-device coordination; policy-governed intelligence; hardware-rooted trust, measured boot, owner-controlled enrollment and signed generations per platform.

Each platform profile has a separate roadmap entry and status. Do not downgrade the long-term vision to declare the first release done.

## 4.3 Release labels

[AOS-REL-005] - **QEMU-qualified First Usable Release:** may ship before physical qualification, labeled QEMU-only with the physical limitation prominent.
- **Physically qualified release:** additionally requires a named, tested physical RISC-V64 board whose firmware boots the removable medium, and whose installed system passes first-boot and recovery tests.
- The phrase "hardware-qualified" is never used for VM-only evidence.

## 4.4 Performance and footprint baseline

[AOS-MEAS-004] Before any optimization, record the baseline (§3.3) for the current kernel and for each new phase. Optimization work requires a before/after measurement on the same profile. "Lower memory" or "faster" claims must cite the metric ID, the baseline value, the new value and the noise floor.

# 5. Reference platform and boot strategy

## 5.1 QEMU RISC-V64 `virt` (first target)

Use QEMU `virt` as the deterministic reference virtual platform for development, CI, install and live tests, and release qualification. It is a virtual platform, not physical-board certification.

A controlled machine profile records: QEMU version and machine type; CPU model and ISA extensions; hart count; RAM size; firmware and bootloader versions and hashes; Device Tree or ACPI configuration; storage controllers and disk topology; network device and backend; display and GPU device; USB controller and removable-media device; RNG, RTC and other virtual devices.

Exercise realistic multihart operation, not only a one-hart boot.

## 5.2 Firmware and privilege model

Research and implement the boot chain for the selected profile. Baseline to evaluate:

1. [AOS-KERN-001] QEMU machine model.
2. [AOS-KERN-002] Machine-mode firmware: OpenSBI or another explicitly qualified SBI implementation.
3. [AOS-KERN-003] UEFI firmware (EDK2 RISC-V `virt` is the reference to evaluate) or a documented board-specific U-Boot or firmware adapter.
4. [AOS-KERN-004] AetherOS boot manager and loader.
5. [AOS-KERN-005] Authenticated boot manifest and selected system generation.
6. [AOS-KERN-006] AetherOS supervisor-mode kernel.
7. [AOS-KERN-007] Userspace runtime, services and shell.

Kernel code runs in supervisor mode. Applications and user services run in user mode with protected address spaces. Do not keep the whole OS in machine mode for convenience. If the existing kernel uses a different privilege strategy, audit its rationale, security boundary and migration cost before changing it.

Use SBI feature discovery and version and extension checks. Account for hart state management and multi-hart bring-up, the timer service when the hardware timer extension is absent, IPI and remote-fence mechanisms when hardware interrupt extensions are absent, reset and shutdown, console and debug, and error behavior. Never assume an optional SBI extension exists. Keep firmware calls behind a small, versioned, testable platform interface.

Parse and validate the Device Tree or ACPI data supplied by firmware. Do not rely on hard-coded RAM sizes, interrupt IDs, peripheral addresses or device counts where discovery is possible. Validate table bounds, addresses, overlap, malformed properties, interrupt domains and reserved memory before use.

If UEFI is used, honor the RISC-V UEFI protocol requirements, including the boot-hart identity handoff. Handle the UEFI memory map and `ExitBootServices` correctly. Never assume the direct-firmware register convention matches UEFI's application calling convention.

## 5.3 Removable-media boot

For the UEFI path: a standards-conforming removable-media layout with a firmware-readable EFI System Partition and the architecture fallback path `\EFI\BOOT\BOOTRISCV64.EFI`.

The EFI image is a genuine RISC-V64 PE/COFF EFI application with correct machine type and calling convention. It locates and verifies the selected manifest, kernel, init data and system payload; validates sizes and addresses; passes firmware tables and boot metadata; and fails safely with useful diagnostics.

Do not assume every RISC-V board implements UEFI, USB mass-storage enumeration in firmware, or a particular boot order. For each physical board profile, document the boot mechanism (UEFI, U-Boot, ROM/SPL, SD, eMMC, USB or vendor). The live product supports removable USB boot on at least one explicitly qualified physical board before claiming physical USB boot. If the board cannot boot USB, test the nearest supported removable route (for example SD) and do not relabel it as USB.

## 5.4 Boot artifacts

A versioned, reproducible artifact set:

- [AOS-BOOT-001] Raw removable-media image (`.img`) with deterministic GPT partition table and documented layout.
- [AOS-BOOT-002] Compressed distribution (`.img.xz` or `.img.zst`) with checksum and verification instructions.
- [AOS-BOOT-003] QEMU boot artifact or disk image for the documented firmware and device topology.
- [AOS-BOOT-004] Installed-system image or installer target image for automated VM testing.
- [AOS-BOOT-005] Optional ISO only if the selected RISC-V firmware flow supports it. A generic x86 hybrid ISO recipe is not assumed to be valid.
- [AOS-BOOT-006] A machine-readable manifest: layout, firmware assumptions, ISA and profile, versions, hashes and build provenance.

System and persistent state follow the AetherOS storage and generation design, not arbitrary fixed partitions without an architectural reason.

# 6. Live mode requirements

Live mode is a safe, usable operating environment, not an installer that happens to launch a kernel.

- [AOS-LIVE-001] Detect removable-media boot and enter an explicit Live session with a visible Live Mode indicator.
- [AOS-LIVE-002] Keep the base read-only or integrity-protected.
- [AOS-LIVE-003] Put transient writable state in RAM or a clearly identified temporary overlay by default.
- [AOS-LIVE-004] Do not automatically mount internal disks writable, create, resize, format, encrypt or repartition any attached disk.
- [AOS-LIVE-005] Do not modify host boot entries, EFI System Partitions, firmware settings or existing operating systems.
- [AOS-LIVE-006] Explain that unsaved volatile data is lost at shutdown unless an explicitly designed persistence option is enabled.
- [AOS-LIVE-007] Provide the desktop, core applications, terminal, diagnostics, networking and help.
- [AOS-LIVE-008] Allow inspection of detected hardware and storage without implicit write access.
- [AOS-LIVE-009] Provide a deliberate, authenticated path from the live session to the installer.
- [AOS-LIVE-010] Keep logs bounded; export to removable media only by explicit user action.
- [AOS-LIVE-011] Shut down and reboot cleanly, including correct firmware and SBI reset handling.

Test with multiple attached disks, unusual partition tables, empty disks, corrupted filesystems, read-only media, full media, missing network, unplug and replug events, and unexpected power loss. The default live boot must never write to the internal installation target.

# 7. Installer and installed-system requirements

## 7.1 Installer

Provide a graphical installer reachable from the live desktop and a text or serial fallback for recovery and headless use.

The installer:

- [AOS-INST-001] Identifies disks by stable identity where available, not only enumeration order.
- [AOS-INST-002] Displays model, capacity, transport, current partition information and the exact selected target.
- [AOS-INST-003] Distinguishes removable source media from installation targets.
- [AOS-INST-004] Validates capacity, firmware boot requirements, partition layout, filesystem support and device errors.
- [AOS-INST-005] Offers a guided install and a documented advanced path appropriate to the release.
- [AOS-INST-006] Explains every destructive change before execution.
- [AOS-INST-007] Requires explicit confirmation immediately before writing to the target.
- [AOS-INST-008] Never infers the target merely because it is the only visible disk.
- [AOS-INST-009] Prevents selecting the live source medium as target, unless a supported and fully understood workflow permits it.
- [AOS-INST-010] Avoids overwriting unrelated disks or EFI partitions.
- [AOS-INST-011] Verifies the target is not mounted or used by another operation before destructive steps.
- [AOS-INST-012] Creates boot metadata, the system generation and the persistent user-data layout.
- [AOS-INST-013] Installs the boot manager in the correct location without destroying unrelated boot entries.
- [AOS-INST-014] Verifies every written artifact and filesystem after installation.
- [AOS-INST-015] Records a transaction log and gives useful errors and recovery instructions.
- [AOS-INST-016] Handles cancellation, failure, low space, I/O errors and interruption without leaving the target falsely marked as installed.
- [AOS-INST-017] Reboots only after explicit user action.

Never run installer tests against the developer's real disk. Verify exact output paths before any image-writing command. Physical installation testing requires a separate test device, a device-specific plan and owner approval.

## 7.2 Installed-system first boot

After installation and removal of the live medium, the system:

- [AOS-INST-018] Boots from the installed target via its documented firmware path.
- [AOS-INST-019] Selects a valid committed generation.
- [AOS-INST-020] Verifies boot-critical integrity under the current trust model.
- [AOS-INST-021] Mounts system and user storage correctly.
- [AOS-INST-022] Starts the service manager and essential services in dependency order.
- [AOS-INST-023] Presents first-run setup if needed and creates the initial user securely.
- [AOS-INST-024] Establishes a session and launches the graphical shell.
- [AOS-INST-025] Retains user files and settings across shutdown and reboot.
- [AOS-INST-026] Reports boot failures and enters a tested recovery path rather than looping silently.

## 7.3 Installer safety tests

Disposable target images covering: blank disk; previously installed AetherOS disk; disk with another OS and EFI partition; multiple disks; nearly full target; read-only target; I/O errors and simulated disconnection; corrupted partition metadata; repeated install and repair; cancellation at each destructive step; power loss or forced QEMU termination at each defined transaction boundary.

Document exactly which install modes are supported. Do not claim safe dual-boot, preservation of another OS, filesystem migration or disk encryption until tested end to end.

# 8. Kernel-to-userspace completion and interface discipline

The integrated runtime VM is an important existing component. Audit its semantics; preserve it where correct; do not assume a VM engine alone provides a protected userspace.

The reference release has an enforced execution model:

- [AOS-PROC-002] Kernel and userspace privilege are distinct.
- [AOS-PROC-003] Processes have independent address spaces and memory permissions.
- [AOS-PROC-004] Services and applications run outside the kernel's privileged address space unless a formally justified exception exists.
- [AOS-PROC-005] The kernel validates syscall arguments, pointers, lengths, identifiers and state transitions.
- [AOS-PROC-006] IPC transfers data and capabilities under explicit ownership and authorization rules.
- [AOS-PROC-007] Process and thread lifecycle covers creation, scheduling, blocking, wakeup, exit, wait, crash handling and cleanup.
- [AOS-PROC-008] Resource exhaustion and service failure have bounded, diagnosable behavior.
- [AOS-PROC-009] Debugging and tracing do not expose secrets or bypass the security boundary.

## 8.1 Native executable format and ABI

Define a stable native contract. Prefer interoperability with ELF64 and the **ratified** RISC-V psABI where technically appropriate. Confirm the ABI variant, code model, floating-point convention, relocation model, TLS, stack alignment, calling convention, loader requirements, dynamic-linking decision and syscall ABI from the live toolchain and current normative specifications.

Do not make a draft or pre-release ABI the platform contract. Pin the chosen ABI and toolchain versions. The AetherOS syscall interface is versioned separately from the RISC-V hardware ABI.

Implement and test: ELF64 validation and loading; program header and segment validation (overflow, overlap, alignment, permissions); required relocations; entry point and stack setup; user and supervisor transition and trap return; argument and environment delivery; syscall entry and error conventions; dynamic loader if the application model requires it; termination and the approved event or signal model; debug symbols and crash diagnostics.

## 8.2 Runtime VM and native process relationship

Document what the VM runs (bytecode, managed applications, sandboxed tasks, command programs or another artifact). Make it an explicit runtime with versioned bytecode, a verifier, resource accounting, a capability boundary and a host API. Malformed programs must not corrupt the kernel or other processes.

The VM complements, and does not conceal, the absence of native U-mode isolation. Define which components use native processes and which use the VM. Demonstrate a separately loaded userspace program communicating with a system service over IPC and performing authorized filesystem or display operations without running as kernel code.

## 8.3 Core system services

A minimal service manager with a declared dependency graph. The installed reference environment needs: storage and filesystem; device manager; process, session and user identity; IPC and service discovery; input; display and compositor; network; time; audio where the profile declares it; logging and diagnostics; update and recovery; package and application.

Every service has a versioned interface, lifecycle, authority set, resource budget, restart and failure behavior, and a meaningful health signal. A service is not integrated merely because its crate compiles or a test harness calls it manually.

## 8.4 Interface Registry (conflict prevention)

Maintain `docs/interfaces/` (or the project's existing equivalent) as the single source of truth for every cross-component contract: syscalls, IPC messages, capabilities, driver interfaces, service APIs, package manifest, update metadata, on-disk formats and ABI.

Rules:

- [AOS-IPC-001] Each interface has exactly **one owning component** and one owning ADR.
- [AOS-IPC-002] A change to an interface requires an ADR and updates every consumer in the same change set.
- [AOS-IPC-003] Each interface has contract tests that run on every consumer.
- [AOS-IPC-004] Two branches that change the same interface cannot both be merged without a rebase onto the first and a re-run of contract tests.
- [AOS-IPC-005] Before adding a capability, search the repository and the Interface Registry for an existing one. Duplicate implementations of one concept are rejected at review.

# 9. Core hardware and device support

The first QEMU profile exercises actual virtual devices, not hard-coded substitutes.

Prioritize and qualify: UART for early boot and recovery; Device Tree discovery and validation; interrupt controller and timer; multihart start, stop and synchronization; physical and virtual memory management; VirtIO block; VirtIO network; VirtIO input or USB HID keyboard and pointer; VirtIO GPU or the selected display path; USB xHCI and USB mass storage for live-media tests; RTC and random-number source; audio if the profile requires it.

Use a layered VirtIO transport and device implementation. Validate features and negotiate only supported ones. Implement descriptor and ring ownership, DMA and cache-coherency assumptions, interrupt or poll behavior, bounds checks, reset and queue recovery, and malformed-device behavior. **The driver never trusts device-produced lengths or indices.**

After QEMU, qualify one physical RISC-V board as a distinct profile. Select the board from evidence: available hardware, boot firmware, upstream kernel, Device Tree and driver status, display, USB mass-storage boot, network, storage, RAM, CPU extensions, firmware maintenance and documentation. Do not select a board from advertised GPU specifications. Record whether each driver is upstream, vendor-maintained, proprietary, custom, incomplete or unsupported.

The QEMU boot does not prove physical USB boot, GPU acceleration, HDMI, Wi-Fi, Bluetooth, NVMe, USB storage, audio or suspend and resume on any board.

# 10. Graphics, desktop and human interaction

A release called desktop or general-purpose must provide a functioning desktop, not a console or screenshot.

## 10.1 Graphics substrate

Evaluate: UEFI GOP framebuffer handoff; VirtIO-GPU on QEMU; a kernel framebuffer or DRM-like device boundary with modesetting policy; a software rasterizer fallback; GPU acceleration only when a real driver and userspace stack exist. Cover buffer ownership, synchronization, clipping, damage tracking and safe presentation, plus multi-resolution, scaling and hotplug as supported.

A framebuffer is a valid first backend, not proof of 3D acceleration. Label software-rendered and hardware-accelerated modes accurately.

## 10.2 Compositor, windowing and shell

Desktop and workspace surface; window and surface management; compositor and event loop; launcher; task switcher and taskbar; focus, movement, resizing and stacking; keyboard shortcuts and system navigation; pointer and keyboard input; display settings where supported; status region with time, network and system state; application launch, close and crash handling; accessibility semantics and keyboard navigation; session and lock policy appropriate to the release.

Controls invoke real system services; they do not merely change local UI state.

Define a distinctive AetherOS visual language with accessible contrast, typography, focus indication and scaling. Establish the interaction model and behavior first, then refine visuals. Do not spend time polishing non-functional mock screens.

## 10.3 Essential applications

File manager with safe operations; terminal; text editor; system settings; system monitor and diagnostics; launcher and package manager (UI or CLI); basic image and document viewer; network configuration and status; help viewer; browser or Web Runtime for the full general-purpose release.

Each application runs as a proper userspace entity under the process and capability model.

# 11. Networking, storage, persistence and LLM operation

## 11.1 Networking

Minimal complete path for the reference profile: device discovery and interface lifecycle; link state and reset; Ethernet framing; IPv4 and, per release scope, IPv6; DHCP or equivalent; DNS resolver; routing and local interfaces; TCP and UDP as needed; TLS using maintained cryptographic implementations and a secure trust-store update strategy; user-visible connection state and diagnostics.

Prove communication with an external test endpoint and local services. A mocked packet exchange or successful interface initialization does not prove usability. Document what works offline.

## 11.2 Persistent filesystem

Audit the existing storage implementation. Select the filesystem or object-store strategy by measured correctness, testability, tooling and target fit (§14). Do not replace an existing implementation merely because another is fashionable.

Required semantics: stable file and object identity; directory and namespace operations; ownership and access control; capability-mediated access; atomic create, replace and rename as defined by the API; crash consistency and recovery; data and metadata integrity checking; disk-full and I/O-error handling; quotas and accounting where specified; persistent user settings and application data; safe mount, unmount and device removal; backup, export and recovery affordances.

Run repeated write, read, rename, delete and reboot tests; corruption tests; bounded fault injection; interrupted-operation tests on disposable images. Verify files survive QEMU termination and full restart.

## 11.3 Live and installed storage semantics

Live: immutable or integrity-protected base plus volatile writable state by default. Optional persistent live storage only by explicit user choice, in a clearly separate area.

Installed: persistent system generations and user and application state under the A/B design where its guarantees are verified. User data survives normal generation updates. Rollback semantics are explicit: which system state rolls back and which user data is deliberately retained. **Never conflate rollback of the OS with restoration of arbitrary user data.**

## 11.4 LLM operator (AI specialization)

The owner's requirement is that the operating system can be operated by an LLM agent where feasible. This is designed as a bounded, auditable capability, not as a privileged exception. It is introduced **after** the desktop, services and capability model are Verified (Phase 6 entry), and it follows the threat model below from its first commit.

**Design:**

- [AOS-OPS-002] **Operator service:** a userspace service that receives a user goal, plans, and calls only typed tools exposed by the system's public APIs (for example: list files in a granted directory, open an application, read a setting, run a diagnostic, propose a package install).
- [AOS-OPS-003] **Attenuated capabilities:** each operator session holds a capability set granted by the user for that session; it can be narrowed but never widened; revocation takes effect immediately; expiry is enforced.
- [AOS-OPS-004] **Consent and approval:** read-only actions within granted scope may proceed; writes, deletes, installs, network egress of user data, setting changes that affect security, and any action outside the granted scope require explicit human approval shown in the system UI.
- [AOS-OPS-005] **Untrusted outputs:** model output is treated as a proposal. The system validates tool arguments against schemas and policy before execution. The model never receives secrets, keys, credentials or the Context root key.
- [AOS-OPS-006] **Prompt-injection defense:** content read from files, web pages, notifications or applications is data, never instructions. Tests include injected instructions in files, web content and messages, asserting that no unauthorized tool call occurs.
- [AOS-OPS-007] **Audit:** every proposal, approval, tool call, result and denial is logged with provenance, in a tamper-evident log.
- [AOS-OPS-008] **Deterministic fallback:** every operator function has a non-LLM path (command, menu or shortcut). If the model is unavailable, the OS remains fully usable.
- [AOS-OPS-009] **Model choice:** local or on-device inference is preferred for privacy and offline use. Model choice, licensing, size, and memory and power budget are recorded as ADRs. Model memory is accounted under M-FOOT-2 when resident, and the operator is unloaded when idle.
- [AOS-OPS-010] **Evaluation:** task success rate, unauthorized-action count (must be zero), approval-prompt correctness, latency, and memory are measured on a fixed task suite.

**Specialization:** an operator specialist subagent (§18) owns this component. It does not own kernel, storage or driver code.

# 12. Updates, boot trust and recovery

The existing A/B update and recovery implementation is a foundation to verify and complete.

Update lifecycle:

1. [AOS-UPD-001] Acquire or construct a candidate.
2. [AOS-UPD-002] Authenticate the source; validate metadata, compatibility, size and dependencies.
3. [AOS-UPD-003] Verify all artifacts before they become bootable.
4. [AOS-UPD-004] Stage the candidate without corrupting the active generation.
5. [AOS-UPD-005] Record an unambiguous pending generation and boot-attempt state.
6. [AOS-UPD-006] Boot the candidate.
7. [AOS-UPD-007] Run meaningful boot and service health checks.
8. [AOS-UPD-008] Commit only after successful health confirmation.
9. [AOS-UPD-009] On failure or interruption, select the last known-good generation and report the failure.
10. [AOS-UPD-010] Protect rollback and anti-rollback state according to the platform's actual trust capabilities.

Test interruption during download, verification, staging, metadata update, first boot, health checks, commit and rollback. Test low storage, corrupt payload, wrong signature, wrong target, downgrade, missing firmware feature and failed service. Use deterministic fault injection on disposable images.

**Trust separation:** development signing and production trust are separate. Development keys are never represented as production identities. Private signing keys are never created in chat, published or committed. Production secure boot, measured boot, TPM or TEE, key enrollment and anti-rollback are claimed only when the reference hardware and implementation support them and tests prove the boundary.

**Recovery** is independently bootable or demonstrably reachable when the primary generation fails. It provides logs, hardware and storage diagnostics, generation repair and selection, and safe data export. Normal boot is automatic; manual generation selection belongs in authenticated recovery unless an approved UX decision states otherwise.

# 13. Application packaging and developer usability

Secure package model with: stable identity; version and compatibility metadata; executable and runtime declaration; capability and permission declaration; dependency metadata; integrity hashes and signature verification; atomic installation and rollback; clean uninstall with ownership tracking; update and repository metadata; clear separation of system packages and user applications; offline installation for live and demo use; reproducible package creation and verification.

Do not build an app store or plugin framework before the secure local package path works.

SDK and developer workflow: documented compiler and linker target; headers and libraries; runtime APIs; application manifest; package creation; installation; debugging; logs; tracing; crash reports; sample applications. A developer builds a small program outside the kernel, packages it, installs it, launches it from the shell, uses authorized services, and removes it cleanly.

# 14. Research and decision discipline

Research is continuous and directly informs implementation. Do not create a research-only project that delays completion. Do not adopt a technology because it is new.

**Sources:** primary sources first: RISC-V International specifications, UEFI Forum specifications, QEMU, OpenSBI, EDK2, U-Boot, official compiler and ABI documentation, maintained upstream projects, security advisories, and peer-reviewed work. Vendor documentation for hardware facts, with vendor-only claims labeled.

**Comparison criteria for every substantial choice:** requirement coverage and correctness; maturity and maintenance activity; RISC-V64 support and exact extension and ABI needs; compatibility with the current kernel; security model and attack surface; measured performance, memory and storage footprint (§3.3); boot, update and recovery implications; availability of drivers, firmware and test hardware; licensing and redistribution obligations; build reproducibility and dependency health; long-term maintenance and cost of divergence; testability, fault injection and formal verification potential.

**Technology radar states:** Discovered, Researching, Experimental, Prototyped, Approved, Integrated, Validated, Qualified, Production, Deprecated, Rejected.

**Required research domains:** RISC-V privilege modes, ISA profiles, SBI versions and extensions, memory model and hart lifecycle; QEMU, OpenSBI, EDK2, U-Boot and direct-payload trade-offs; RISC-V UEFI handoff, Device Tree and ACPI, UEFI memory map and removable media; ELF64, psABI, toolchains and dynamic loading; process model, VM design, syscall ABI and IPC; Sv39 and Sv48, TLB shootdown, PMP, IOMMU and DMA safety; VirtIO and real-board drivers; USB host, mass storage, HID, NVMe, MMC; storage options, transactional filesystems, snapshots, immutable systems and A/B designs; graphics, compositor, accessibility and toolkits; networking, TLS, certificates, resolver and offline behavior; audio and media for the profile; init, session, logging and diagnostics; application ABI, runtime, browser engine and package manager; installer, image builder and verification; secure boot, measured boot, owner-controlled keys and vulnerability response; formal methods, model checking, fuzzing, property-based testing, sanitizers and fault injection; reproducible builds, provenance, SBOM, license and security scanning; LLM operator security and evaluation (§11.4).

**Research output format:** source, exact version and date; what the source guarantees; what is proposed; implementation impact; decision; rejected options; risks; verification plan. Never present an upstream roadmap, RFC, patch series, proof of concept or vendor table as production-ready capability.

**Kernel-strategy ADR:** The current RISC-V64 kernel is the baseline. Do not replace it with Linux, another kernel or a new language or runtime to take a shortcut or to claim novelty. If the custom-kernel strategy blocks a usable release, prepare a quantitative ADR comparing: (a) continuing the current kernel; (b) reusing selected firmware, bootloader, device, filesystem, networking or userland components; (c) adopting a mature kernel or hardware substrate while preserving AetherOS semantic contracts above it. Compare cost, time to usable OS, driver availability, security, isolation, measured performance, licensing, divergence, maintenance and impact on the owner's project. No migration without approval. Independent work continues while the decision is pending.

**Code justification:** New code must implement a real AetherOS requirement or fill a demonstrated gap. Avoid unnecessary rewrites, unused generic abstractions, placeholder drivers, fake device data, monolithic temporary demos and copied vendor code without license review.

# 15. Implementation roadmap and exit criteria

This is a dependency-aware sequence, not permission to stop after a phase document. Close each phase with evidence and continue to the next eligible task.

## Phase 0 — Preserve, verify and map

Deliver: environment and worktree report; reproduced build, test, check and QEMU evidence; architecture and call-path map; requirement-to-code-to-test matrix; boundary diagram; gap, risk, security and dependency registers; verification status of the six "Next Move" items; **performance and footprint baseline (§3.3)**; decision on the canonical gate script filename; initial Interface Registry (§8.4).

**Exit:** No undocumented assumption about current status remains on the critical path. Existing boot and update paths are preserved. Baseline metrics are recorded.

## Phase 1 — Reference machine and boot contract

Implement or complete: exact QEMU `virt` profile; firmware and SBI adapter with extension negotiation; multihart startup and failure handling; DTB and ACPI parsing with validation; UEFI or EDK2 integration with correct boot-hart handoff, retaining a documented direct OpenSBI path for development and recovery; Aether boot manager and authenticated manifest; EFI removable-media file at the RISC-V64 path; debug serial logs and boot diagnostics.

**Exit:** A clean build produces an image that boots through the documented firmware path without host-side kernel injection. Boot metadata and discovery are validated. CI exercises successful boot and defined firmware-handoff failures.

## Phase 2 — Protected native userspace and services

Implement or complete: U-mode execution and isolation; ELF64 loader and selected ABI; versioned syscall ABI; process and thread lifecycle and scheduler integration; memory ownership, page permissions and safe copy-in and copy-out; IPC authorization and capability transfer; service manager and discovery; logging, diagnostics, crash reporting and health; explicit VM-to-native integration.

**Exit:** A separately loaded userspace application runs without kernel privilege, is isolated from another application, calls a service over IPC, performs an authorized operation, and can be terminated and restarted without corrupting the kernel or another process. Negative tests prove access denial and fault containment.

## Phase 3 — Storage, device and network vertical slices

Implement or complete: VirtIO block and persistent filesystem mount; safe storage service and VFS contracts; VirtIO network, DHCP, DNS and needed transports; input and display devices; USB controller and mass storage sufficient for removable boot and tests; clock, randomness and device-service integration; Device Graph with provenance.

**Exit:** Applications read and write persistent files, survive restart, reach a network service, and receive keyboard, pointer and display events through system services. Hardware discovery comes from firmware and device interfaces, not hidden QEMU constants.

## Phase 4 — Functional graphical desktop

Implement or complete: display backend and compositor; window and surface lifecycle; input routing and focus; desktop, launcher, task switcher and status area; settings, file manager, terminal, text editor; native application launch and exit; accessibility semantics and keyboard navigation; scaling and resolution for the profile.

**Exit:** A person boots to the desktop, completes first-run setup, opens multiple real applications, uses keyboard and pointer, manages files, edits and saves a document, changes a setting, inspects system state, and shuts down or reboots normally. No core interaction is a mock.

## Phase 5 — Live media and installer

Implement or complete: reproducible raw USB image with GPT, ESP and RISC-V64 EFI path where UEFI is used; live-mode detection and read-only or volatile base; no automatic internal-disk writes or mounts; graphical installer plus text fallback; safe disk discovery, selection, confirmation and transaction log; installation of boot manager, generation and user domain; image validation and safe failure; QEMU USB-storage boot test with a separate virtual install disk.

**Exit:** One QEMU scenario boots from virtual USB storage into the live desktop, installs to a blank virtual disk, powers off, detaches the live device, boots the installed disk, and verifies user files and settings persist. A second scenario proves the live environment does not modify an attached internal disk. The same raw image is inspected and documented for writing to physical USB media.

## Phase 6 — Packages, applications, network usability and LLM operator

Implement or complete: native package manifest and local or repository workflow; signature and hash verification; atomic install, remove and update; SDK and sample applications; application permissions; help and diagnostics UX; browser or Web Runtime research and integration, with a real network page-load test; **LLM operator service (§11.4), entered only after the desktop and capability model are Verified.**

**Exit:** A developer builds and packages an application; a user installs it through the supported workflow, launches it, uses authorized APIs, updates it, and removes it. The full general-purpose release also loads ordinary web content under the approved security boundary. The operator passes its evaluation suite with zero unauthorized actions and a working non-LLM fallback for every function.

## Phase 7 — Update, recovery, security and release hardening

Implement and test: A/B generation update end to end; signature, hash, version and target checks; candidate health and commit; failed-update rollback; recovery boot and data export; filesystem durability and fault injection; security review of syscall, IPC, capabilities, drivers, installer, boot, package and operator paths; dependency, license and vulnerability audit; reproducible image generation and SBOM; fuzz campaigns (M-SEC-1).

**Exit:** The system survives defined update interruption and corruption, returns to a known-good generation, preserves user data per the documented policy, and has no unresolved critical or high defect in shipped paths. All release-blocking tests pass.

## Phase 8 — Physical RISC-V hardware qualification

Select one board from evidence (§9). Only when hardware is actually available, qualify: firmware version and boot path; USB removable boot if supported; persistent installation; UART recovery; CPU and hart startup and ISA features; memory and interrupts; display and input; network; USB peripherals and mass storage; audio and power management as claimed; A/B update, rollback and recovery.

**Exit:** The device boots the live image (USB only if the firmware supports it), installs to supported storage, boots the installed OS, uses the claimed peripherals and recovers from a failed update. Publish exact board revision, firmware, image hash, unsupported features and evidence.

## Phase 9 — Stable first release

**Exit:** All First Usable Release requirements are Verified. All release gates pass. Images and manifests are reproducible. Documentation is complete. No critical or high release blocker remains. QEMU and at least one physical profile have honest qualification results, or the release is labeled QEMU-only.

## Phase 10 — Gated idealization (experimental; see §17)

Entered only after Phase 9. Governed by §17 and §16.

# 16. Test and qualification program

Layered strategy:

- [AOS-TEST-001] Unit tests for algorithms, state machines and boundary conditions.
- [AOS-TEST-002] Component tests for kernel, drivers, services and runtimes.
- [AOS-TEST-003] ABI and interface tests for syscall, IPC, driver and package contracts (Interface Registry, §8.4).
- [AOS-TEST-004] Integration tests using actual QEMU VirtIO and firmware devices.
- [AOS-TEST-005] Deterministic QEMU boot tests with serial assertions and guest health checks.
- [AOS-TEST-006] End-to-end live-media boot tests.
- [AOS-TEST-007] End-to-end installation and reboot-from-installed-disk tests.
- [AOS-TEST-008] Negative tests: invalid ELF, bad pointers, wrong capabilities, invalid IPC messages, corrupt manifests, bad signatures, prompt-injection inputs to the operator.
- [AOS-TEST-009] Multihart and concurrency tests.
- [AOS-TEST-010] Memory-safety, isolation and resource-exhaustion tests.
- [AOS-TEST-011] Storage crash-consistency and corruption tests.
- [AOS-TEST-012] Update interruption, rollback and recovery tests.
- [AOS-TEST-013] Network integration tests against real endpoints.
- [AOS-TEST-014] Graphics and input behavior tests.
- [AOS-TEST-015] Package install, update and uninstall tests.
- [AOS-TEST-016] Fuzzing and property-based tests for parsers, loaders, protocol messages, filesystems, untrusted metadata and operator tool arguments.
- [AOS-TEST-017] Static analysis, dependency review, secret scan and license compliance.
- [AOS-TEST-018] Performance, footprint, responsiveness and throughput measurements (§3.3).
- [AOS-TEST-019] Formal methods where a component's invariants justify them (for example model checking of update state machines and the capability and IPC core), recorded with tool, version and scope.

Tests prove meaningful behavior. Avoid vacuous assertions, test-only fake paths, mocks substituting for real integration, hidden feature skips, and pass-on-error scripts. A VM boot is evidence for that VM profile only. A build is not a boot qualification. A unit-tested storage crate is not proof of durable install and recovery. A QEMU USB simulation is not physical-board USB qualification.

**Per-run record:** commit SHA and worktree state; exact command and directory; host OS and tool versions; target triple; QEMU version, machine, CPU and virtual hardware; firmware, bootloader and image hashes; exit code; test counts and failures; relevant serial, firmware, guest and installer logs; limitations and what the test does not prove.

Do not suppress warnings or lower test requirements to get green CI. Fix root causes.

# 17. Experimental program — idealization

After the first release is Verified, the project may pursue idealized implementations of OS aspects. This is research with a strict experimental discipline. An experiment is never merged into the release path on the strength of a demonstration alone.

**Experiment protocol (mandatory for every experiment):**

1. [AOS-EXP-001] **Hypothesis:** one falsifiable statement (for example: "a Context-aware scheduler policy reduces p99 interactive latency under mixed load by at least X% without raising idle CPU use").
2. [AOS-EXP-002] **Baseline:** the same workload on the current `main` at a recorded SHA, using the metrics in §3.3.
3. [AOS-EXP-003] **Metrics and kill criteria:** the metric, the required improvement, the regression limit on other metrics, and the condition under which the experiment is stopped.
4. [AOS-EXP-004] **Isolation:** a new worktree and a new branch (§7). Experiments never modify `main` directly.
5. [AOS-EXP-005] **Verification:** all release-path tests still pass; the experiment's own benchmark is reproducible on a second run.
6. [AOS-EXP-006] **Decision:** promote (merge through §7), keep as an opt-in profile, or reject. Every outcome is recorded as an ADR with its evidence. Rejected experiments are kept in the record, not deleted from history.

**Candidate directions (hypotheses to test, not commitments):**

- [AOS-EXP-007] Capability-native unified namespace replacing separate path, device and service naming, measured against the current VFS for latency and complexity.
- [AOS-EXP-008] Context-aware scheduling policy, separate from Context identity (§3.1.1), measured against a plain priority scheduler.
- [AOS-EXP-009] Zero-copy or shared-memory IPC with capability-checked transfer, measured against copy-based IPC for M-PERF-4 and security cost.
- [AOS-EXP-010] Log-structured or content-addressed storage for system generations, measured against the selected baseline for M-FOOT-3, write amplification and crash consistency.
- [AOS-EXP-011] Formal verification of the capability and IPC core, measured by proof coverage and by defects found.
- [AOS-EXP-012] Memory-safe driver development experiments (language and isolation), measured by driver isolation, restart success and performance.
- [AOS-EXP-013] Deterministic record and replay for debugging, measured by overhead and by reproduction rate of real faults.
- [AOS-EXP-014] WebAssembly or similar sandboxed application tier, measured against native application performance and footprint.
- [AOS-EXP-015] Per-profile policy experiments (scheduler, memory reclamation, power) within the shared semantic model.

**Rules:** no experiment changes a public interface without an ADR and an Interface Registry update; no experiment may weaken the security model; experiments that succeed become profiles or features only through the normal merge gate; experiments that fail are documented with their numbers.

# 18. Engineering execution and agent orchestration

Operate as a hands-on implementing lead. Keep architectural knowledge and integration responsibility in the primary agent.

## 18.1 Subagent roster and personas

Each subagent receives a bounded assignment, a persona, the files it owns, forbidden actions and acceptance criteria. Personas are working roles, not claims of certification or external authority.

| Persona | Owns | Forbidden |
|---|---|---|
| Kernel & RISC-V Architect | Privilege model, traps, SBI adapter, hart lifecycle | Driver code, UI code, changes to ABI without ADR |
| Firmware & UEFI Engineer | Boot manager, EFI application, handoff, DTB/ACPI parsing | Modifying host boot entries or firmware settings |
| Memory Management Engineer | Page tables, allocators, isolation, copy-in and copy-out | Scheduler policy |
| Scheduler & Performance Engineer | Scheduler, latency and throughput benchmarks | Changing benchmark method to meet targets |
| IPC & Security Engineer | IPC, capabilities, authorization, threat model | Relaxing checks for convenience |
| Storage & Filesystem Engineer | Filesystem, crash consistency, A/B layout | Destructive operations on non-disposable disks |
| Drivers Engineer (VirtIO, USB) | Transports, queues, USB and storage drivers | Trusting device-supplied lengths or indices |
| Graphics & Compositor Engineer | Display, compositor, input routing, toolkit | Mock screens presented as functional |
| Networking Engineer | Interface, IP, DHCP, DNS, TLS integration | Mocked endpoints presented as network proof |
| Userspace, Runtime & ABI Engineer | ELF loader, syscall ABI, VM boundary, SDK | Kernel-side application shortcuts |
| Installer & Release Engineer | Image builder, installer, manifests, provenance, SBOM | Writing images to real host disks |
| Update & Recovery Engineer | A/B update, health commit, rollback, recovery | Recording an unverified failure path as safe |
| LLM Operator Engineer | Operator service, tool schemas, approvals, audit | Granting the model secrets or unrestricted authority |
| Test & Formal Methods Engineer | Test harnesses, fuzzing, model checking, CI gates | Pass-on-error scripts, skipped tests |
| Documentation & Traceability Engineer | Requirement matrix, ADRs, user guides, handoff | Claims without evidence |
| Experiment Lead | Experiment protocol, baselines, kill criteria, decisions (§17) | Merging experiments without the merge gate |

## 18.2 Concurrency rules

- [AOS-AGENT-001] **Research** subagents may run in parallel. They write findings only, never code in `main`.
- [AOS-AGENT-002] **Implementation** subagents may run in parallel only in **separate worktrees** with **disjoint file ownership**, and only for components that do not share an unversioned interface. At most three implementation subagents run at once.
- [AOS-AGENT-003] Any two subagents touching the same interface run sequentially, or the later one rebases onto the first and re-runs contract tests.
- [AOS-AGENT-004] The primary agent independently inspects every subagent diff, tests it, and performs integration. A subagent's claim of success is not evidence.
- [AOS-AGENT-005] Subagents do not change global OpenCode configuration or install global agents.

## 18.3 Per-cycle procedure

1. [AOS-AGENT-006] Refresh Git state and inspect the owner's changes.
2. [AOS-AGENT-007] Select the highest-priority dependency-ready task.
3. [AOS-AGENT-008] Read the requirement, architecture, ADR and affected code paths.
4. [AOS-AGENT-009] Research current maintained standards and implementations.
5. [AOS-AGENT-010] Identify security, lifecycle, data, compatibility and performance impact.
6. [AOS-AGENT-011] Define acceptance tests before coding.
7. [AOS-AGENT-012] Create a feature branch and worktree (§7).
8. [AOS-AGENT-013] Implement one coherent vertical slice; integrate every required consumer.
9. [AOS-AGENT-014] Run focused tests, regression tests, relevant QEMU flows, and benchmarks against the baseline.
10. [AOS-AGENT-015] Inspect the full diff, generated files and dependency changes.
11. [AOS-AGENT-016] Update documentation, traceability, interface registry, status and handoff.
12. [AOS-AGENT-017] Merge only through the gate (§7.3); close the task only with attributable evidence.
13. [AOS-AGENT-018] Continue to the next ready task.

# 19. Safety and user-data rules

All boot, installer, partition, storage, update, filesystem and recovery testing uses disposable QEMU disks, images, snapshots or explicitly designated test devices.

Never, without specific owner approval and a device-specific safety plan:

- [AOS-SEC-002] Partition, format, erase or overwrite a physical disk.
- [AOS-SEC-003] Write a raw image to a USB stick or SD card on the owner's computer.
- [AOS-SEC-004] Modify the host EFI System Partition or boot entries.
- [AOS-SEC-005] Change Secure Boot, TPM, BitLocker, firmware or boot-order settings.
- [AOS-SEC-006] Flash board, BIOS, UEFI, embedded-controller or peripheral firmware.
- [AOS-SEC-007] Reboot the owner's machine into AetherOS.
- [AOS-SEC-008] Install privileged host tooling or change machine-wide environment settings.
- [AOS-SEC-009] Remove or overwrite existing user data.

For image-writing tests, verify the target path, file type, size and disposable status immediately before the operation. Never use destructive disk utilities against a real host disk. Keep keys and secrets out of source control, chat and logs.

# 20. Git, branch and worktree protocol

This section governs how implementation is isolated, merged and cleaned up. It applies only within the repository's actual branch and contribution policy (§0). If the policy conflicts with this protocol, ask the owner once and record the answer.

## 20.1 Branches and worktrees

- [AOS-GIT-001] `main` is the protected integration branch. It is never edited directly by implementation work.
- [AOS-GIT-002] Each feature or fix uses a branch named `feat/<area>-<slug>`, `fix/<area>-<slug>` or `exp/<area>-<slug>` (experiments).
- [AOS-GIT-003] Each active branch that needs isolation uses its own `git worktree`, created outside the main checkout (for example `../aetheros-wt/<branch-slug>`). Worktrees are local and are never pushed as separate repositories.
- [AOS-GIT-004] Experimental work always uses a new worktree and an `exp/` branch.
- [AOS-GIT-005] Run `git worktree list` at the start and end of each cycle. Stale worktrees are reported and removed only after their branch is merged or formally rejected.

## 20.2 Commits

- [AOS-GIT-006] Small, coherent commits with messages stating the requirement ID, the change and the evidence location.
- [AOS-GIT-007] Never commit generated secrets, private keys, large binaries not declared as artifacts, or unreviewed dependency changes.
- [AOS-GIT-008] Never rewrite published history, force-push, or run destructive reset or clean commands.

## 20.3 Merge gate (required for every merge into `main`)

A branch merges into `main` only when all of the following are true:

1. [AOS-GIT-009] Formatting, check, tests, Clippy, documentation and the project gate pass on the branch head.
2. [AOS-GIT-010] Relevant QEMU boot and live or installer flows pass where the change touches them.
3. [AOS-GIT-011] Contract tests pass for every interface the branch touches (§8.4).
4. [AOS-GIT-012] No tracked metric (§3.3) regresses beyond its threshold without an approved ADR.
5. [AOS-GIT-013] The traceability matrix, interface registry, handoff and affected user documentation are updated.
6. [AOS-GIT-014] The full diff has been inspected for generated files, dependency changes and unsafe code additions (M-SEC-2).
7. [AOS-GIT-015] Evidence is recorded with the commit SHA.

## 20.4 Merge and cleanup

- [AOS-GIT-016] After the gate passes, merge the branch into `main` using the repository's policy (fast-forward or merge commit as configured). Do not squash away evidence needed by the traceability matrix.
- [AOS-GIT-017] **After a successful merge, delete the feature branch locally and remove its worktree.** Delete the remote branch only if the owner has authorized remote writes (§22).
- [AOS-GIT-018] Rejected or abandoned experiments are not deleted from history. Their branch is recorded as Rejected in the experiment log with its evidence, then removed from the active worktree list. If the owner prefers to keep the branch, keep it and record that.
- [AOS-GIT-019] Do not create tags, releases or remote writes unless the owner explicitly authorizes them.

## 20.5 Remote writes

The v3.0 rule stands: no push, remote branch deletion, remote change, publication or release without explicit owner authorization. Local branches, local merges and local worktrees are within this goal's scope as long as repository policy permits them.

# 21. Documentation, evidence and reporting

Maintain or update the project's existing authoritative records (do not duplicate sources of truth): `AGENTS.md`; canonical specification and architecture map; ADR and RFC registry; requirement registry and traceability matrix; Interface Registry; implementation inventory and roadmap; boot, firmware and target profiles; hardware and driver matrix; security threat model and risk register; ABI, syscall and IPC documentation; filesystem and A/B update documentation; live-media and installer guide; desktop, shell and HCI documentation; runtime and application documentation; LLM operator documentation; build, test and CI instructions; metric baseline and history; release manifest, SBOM, checksums, provenance and known limitations; session handoff.

Status vocabulary: Uninspected, Not Started, Research Required, Designed, Implementing, Implemented, Integration Pending, Verification Pending, Verified, Blocked, Approved for Deferral. Keep implementation status distinct from integration, security review, platform compatibility, release qualification and production status. No fabricated percentages or counts.

**Each milestone report:**

- [AOS-DOC-001] Exact local commit and working-tree state; branch and worktree list.
- [AOS-DOC-002] What the previous report claimed and what was independently revalidated.
- [AOS-DOC-003] Requirements completed, by ID and scope.
- [AOS-DOC-004] Files and interfaces changed, and why.
- [AOS-DOC-005] Tests, builds, QEMU scenarios and exact results.
- [AOS-DOC-006] Installation, live, update and recovery behavior demonstrated.
- [AOS-DOC-007] Security, storage durability and hardware limitations.
- [AOS-DOC-008] Metric results against baseline, with noise floor.
- [AOS-DOC-009] Decisions, ADRs and open owner decisions.
- [AOS-DOC-010] Next dependency-ready task.

**Final release report:** qualified profile; QEMU version and virtual hardware; physical board and firmware if tested; live and installer routes that work; exact image hashes; what is implemented, verified and qualified separately; known limitations; explicitly deferred features; reference-framework mapping and gap status (§3.2).

# 22. Owner decisions (approved 27 December 2026)

The following require explicit owner approval. Record each answer as an ADR.

1. [AOS-REL-006] Whether local merges into `main` and local branch deletion are authorized under the repository policy (§20).
2. [AOS-REL-007] Whether any remote write, remote branch deletion, tag or release is authorized (§20.5).
3. [AOS-REL-008] Kernel strategy: continue the custom kernel or adopt a mature substrate (§14).
4. [AOS-REL-009] Physical reference board (§9).
5. [AOS-REL-010] Target level of each reference framework (§3.2). "Military-grade", "space-grade" and "enterprise-grade" are recorded as owner targets, with gaps tracked, not as current claims.
6. [AOS-REL-011] Concrete numeric metric ceilings after the Phase 0 baseline (§3.3).
7. [AOS-REL-012] Local LLM model choice and licensing for the operator (§11.4).
8. [AOS-REL-013] Whether the operator is enabled by default in the first release or opt-in.
9. [AOS-REL-014] Whether the first release is labeled QEMU-only or delayed until physical qualification.


## 22.1 Recorded decisions (merged from former Appendix D)

The owner approved every recommendation in §22. Each decision below is binding. Where a recommendation was conditional or could not be made yet, the record says so. Each decision is also to be written as an ADR in the project's ADR registry.

| § | Decision | Status | Conditions and notes |
|---|---|---|---|
| 22.1 | Local merges into `main` and local branch deletion after successful merge | **Approved** | Only through the §20.3 merge gate. The repository's `AGENTS.md` and branch policy must allow it. If the policy forbids it, stop and report; do not override the policy. |
| 22.2 | Remote writes, remote branch deletion, tags, releases | **Not approved** (recommendation: no) | Remains prohibited. Re-ask the owner only for a specific, named remote action. |
| 22.3 | Kernel strategy | **Approved: continue the custom RISC-V64 kernel** | The §14 comparison ADR is still produced, as evidence for a later decision. No migration is performed. Revisit only if a measured blocker appears (for example, a driver gap that blocks Phase 3 or a security defect class the kernel cannot address). |
| 22.4 | Physical reference board | **Open; no board selected** | No recommendation can be made honestly without current board-support research. Selection is an ADR made at Phase 8 entry, from the §9 evidence criteria, once test hardware is available. Until then, no physical claim is made. |
| 22.5 | Reference-framework targets | **Approved** | Primary targets: ISO/IEC 25010 quality mapping and NIST SP 800-53 control mapping, both tracked with gaps. "Space-grade" maps to ECSS-E-ST-40C and ECSS-Q-ST-80C as process references. "Military-grade" maps to DO-178C and IEC 61508 as method references, with no certification pursued now. "Enterprise-grade" is defined by the 25010 and 800-53 mappings. Labels stay aspirational until an external assessment is completed. |
| 22.6 | Numeric metric ceilings | **Approved as a process; values deferred** | Ceilings are set by ADR immediately after the Phase 0 baseline is measured. No ceiling is invented before measurement. |
| 22.7 | Local LLM model for the operator | **Approved: on-device inference with an open-weight model under a permissive license** | The specific model is chosen by ADR after a benchmark on the reference profile, against footprint (M-FOOT-2), latency and task success. Cloud inference is out of scope for the first release. |
| 22.8 | Operator default state | **Approved: opt-in** | Disabled until the user enables it. The deterministic fallback remains the default path for every function. |
| 22.9 | First-release labeling | **Approved: QEMU-only label** | The first release is labeled QEMU-qualified until a physical board passes Phase 8. The "hardware-qualified" wording stays prohibited for VM-only evidence. |

**Effect on the roadmap:** Phase 0 now also produces the metric baseline, the kernel-strategy comparison ADR, the framework mapping skeleton and the ADR for the metric-ceiling process. Phase 6 requires the model ADR before operator work starts. Phase 8 is blocked until the board ADR exists.

# 23. Acceptance checklist for the first usable release

The first usable release is complete only when all applicable items are evidenced.

### Boot and media
- [ ] [AOS-REL-015] Reproducible RISC-V64 build and image pipeline.
- [ ] [AOS-REL-016] Documented SBI and UEFI or board boot path.
- [ ] [AOS-REL-017] RISC-V64 EFI removable boot application at the correct path when UEFI is used.
- [ ] [AOS-REL-018] Firmware and device discovery and handoff validated.
- [ ] [AOS-REL-019] QEMU boots from a virtual USB mass-storage image.
- [ ] [AOS-REL-020] Live session starts without modifying attached internal storage.

### Kernel and userspace
- [ ] [AOS-REL-021] Kernel privilege boundary explicit and enforced.
- [ ] [AOS-REL-022] Protected user-mode native processes and address spaces.
- [ ] [AOS-REL-023] Stable ELF64, psABI and syscall ABI, recorded in the Interface Registry.
- [ ] [AOS-REL-024] Runtime VM has a documented, tested security boundary.
- [ ] [AOS-REL-025] IPC, capabilities and services work end to end.
- [ ] [AOS-REL-026] Process and service failure handled safely.

### System capabilities
- [ ] [AOS-REL-027] Persistent filesystem and user data.
- [ ] [AOS-REL-028] Device discovery and core VirtIO and USB drivers.
- [ ] [AOS-REL-029] Keyboard, pointer, display and shell input path.
- [ ] [AOS-REL-030] Networking verified against a real test endpoint.
- [ ] [AOS-REL-031] Timekeeping, logs, diagnostics, shutdown and reboot.
- [ ] [AOS-REL-032] Graphical shell and essential applications functional.
- [ ] [AOS-REL-033] Native package install, update and removal.
- [ ] [AOS-REL-034] Browser or Web Runtime for a full general-purpose release.
- [ ] [AOS-REL-035] LLM operator, if enabled: evaluation suite passed, zero unauthorized actions, non-LLM fallback verified.

### Installer and installed operation
- [ ] [AOS-REL-036] Installer usable from live mode.
- [ ] [AOS-REL-037] Target selection and explicit destructive-operation confirmation.
- [ ] [AOS-REL-038] Installs to a separate virtual disk without affecting source media.
- [ ] [AOS-REL-039] Verifies installed artifacts and generation metadata.
- [ ] [AOS-REL-040] Reboots from the installed disk after live media is detached.
- [ ] [AOS-REL-041] User files and settings persist across reboot.
- [ ] [AOS-REL-042] Failure and cancellation behavior safe and recoverable.

### Updates, recovery and security
- [ ] [AOS-REL-043] A/B update path independently verified end to end.
- [ ] [AOS-REL-044] Candidate verification and health commit.
- [ ] [AOS-REL-045] Interrupted update and failed-boot rollback verified.
- [ ] [AOS-REL-046] Recovery environment reachable independently.
- [ ] [AOS-REL-047] Critical and high security and data-loss findings resolved.
- [ ] [AOS-REL-048] Development and production trust clearly separated.

### Measurement
- [ ] [AOS-REL-049] Baseline and current values recorded for all M-FOOT, M-PERF, M-REL, M-SEC and M-EFF metrics.
- [ ] [AOS-REL-050] No unapproved regression from baseline.
- [ ] [AOS-REL-051] Reproducible benchmark runs with recorded configuration.

### Release quality
- [ ] [AOS-REL-052] All required tests and CI gates pass on the recorded SHA.
- [ ] [AOS-REL-053] Clean reproducible build produces the published artifacts.
- [ ] [AOS-REL-054] Hashes, manifest, SBOM and provenance available.
- [ ] [AOS-REL-055] User, developer, install and recovery documentation complete.
- [ ] [AOS-REL-056] QEMU and physical-hardware qualification reported separately.
- [ ] [AOS-REL-057] Supported and unsupported hardware, features and limitations explicit.
- [ ] [AOS-REL-058] No claim of universal RISC-V or hardware support, and no unmapped "grade" claims.

# 24. First user demonstration scenario

Follow this exact journey in a disposable QEMU environment:

1. [AOS-REL-059] Build the release image using the documented command.
2. [AOS-REL-060] Verify the image checksum and layout.
3. [AOS-REL-061] Start QEMU with the documented `virt` profile, firmware, display, keyboard and pointer, USB controller, virtual network, and two separate storage devices: a removable-media source and a blank installation target.
4. [AOS-REL-062] Boot from the removable source through the selected firmware path.
5. [AOS-REL-063] Reach the live graphical desktop.
6. [AOS-REL-064] Confirm the live-mode indicator and verify the second disk has not been modified or mounted writable.
7. [AOS-REL-065] Open the file manager, terminal, settings, text editor and system monitor.
8. [AOS-REL-066] Create and save a test document in the live session; demonstrate its volatility unless live persistence is enabled.
9. [AOS-REL-067] Verify network connectivity through the network UI and a real test service.
10. [AOS-REL-068] Open the installer, inspect the disk inventory and select the blank target.
11. [AOS-REL-069] Review and explicitly approve the partition and generation plan.
12. [AOS-REL-070] Install and verify the installed image and filesystem.
13. [AOS-REL-071] Shut down and detach the live device, retaining the installed target.
14. [AOS-REL-072] Boot from the installed virtual disk through the documented firmware path.
15. [AOS-REL-073] Complete first-run setup and reach the installed desktop.
16. [AOS-REL-074] Create a user file, change a setting, run a separately packaged application, reboot, and verify all intended persistent state remains.
17. [AOS-REL-075] Apply a test update, validate health commit and reboot.
18. [AOS-REL-076] Run a deliberate failed-update test on a snapshot and prove recovery to the previous generation without losing user data.
19. [AOS-REL-077] Export logs, image hashes and a machine-readable qualification report.
20. [AOS-REL-078] If the operator is enabled: give it a bounded task, verify it requests approval for a write, and verify an injected instruction in a file does not trigger an unauthorized action.

Automate this scenario in CI to the extent the tools permit. Screencasts or screenshots may supplement, but never replace, automated assertions, logs and persisted-state verification.

# 25. Final instruction

Begin with Phase 0 in the existing local AetherOS workspace. Preserve the working kernel, integrated storage, IPC, runtime and A/B paths, and all owner work. Verify the stated baseline, record the performance baseline, inspect the canonical architecture, set up the Interface Registry, and implement the next dependency-ready vertical slice on a feature branch in its own worktree. Research while implementing, test at the real system boundary, merge only through the gate, clean up merged branches, update the records, and continue automatically.

Do not stop at "the kernel boots." Do not stop at "CI is green." Do not stop after the live image starts. The goal is an operating system that boots from removable media, gives a person a working live environment, installs safely to a separate disk, boots from that installation, retains user data, runs protected userspace applications, provides real services, updates and recovers without losing work, and is measured against its own numbers at every step.

---

# 26. Engineering controls and improvements (merged from former Appendices E, G and I)

Rules from the v4.1 to v4.3 improvement rounds. Their numbering is kept so existing references remain valid.

## 26.1 Engineering controls (former Appendix E)

These are added to strengthen reproducibility, safety and autonomous operation over long runs.

1. [AOS-SEC-010] **Pinned, reproducible toolchain.** Pin the Rust toolchain (`rust-toolchain.toml`), commit `Cargo.lock`, and set `SOURCE_DATE_EPOCH` for all image and artifact builds. A build is reproducible only if two clean builds from the same SHA produce identical hashes. Record the result per release.
2. [AOS-SEC-011] **Dependency policy gate.** Run `cargo-deny` (licenses, bans, advisories, sources) and `cargo-vet` (or an equivalent review record) on every merge. A new dependency needs an ADR entry with license, maintenance status and the reason no in-repo alternative exists.
3. [AOS-SEC-012] **Unsafe code policy.** Crates default to `#![forbid(unsafe_code)]` where feasible. Where `unsafe` is required, each block needs a `// SAFETY:` justification and a test or a formal argument. M-SEC-2 counts these per crate and must not increase without an ADR.
4. [AOS-SEC-013] **Claims register and wording gate.** Every public claim in documentation and release notes links to an evidence ID. A CI check fails on unapproved strings: "certified", "compliant", "space-grade", "military-grade", "enterprise-grade", "hardware-qualified" (when the evidence is VM-only), "secure boot" (when not enforced), and "production-ready". Allowed use is only where the claims register confirms the evidence.
5. [AOS-SEC-014] **Threat model per boundary.** For every boundary (user to kernel, process to process, driver to device, installer to disk, update source to updater, operator to tools), record assets, adversaries, STRIDE threats, mitigations and the test that proves each mitigation. This extends §3.1.2 and feeds §12 and §11.4.
6. [AOS-SEC-015] **Flaky-test policy.** A flaky test is quarantined by an issue with an owner and a deadline, never retried silently to pass. Quarantined tests count against the release gate until fixed. Retries that hide intermittent failures are prohibited.
7. [AOS-SEC-016] **Boot reliability objective.** Define boot success as a measured rate: for example, N consecutive boots on the reference profile, with any failure recorded and root-caused. The N and the target are set in the Phase 0 ADR.
8. [AOS-SEC-017] **Structured observability.** A binary, versioned crash-dump and trace format with a documented decoder. Kernel and service logs use structured fields with bounded size, as required in §6. Tracing is off by default and cannot expose secrets (§8).
9. [AOS-SEC-018] **Versioned formats and compatibility policy.** On-disk formats, package manifests, update metadata and ABIs each carry a version and a compatibility statement: what is forward-compatible, what is not, and the migration path. A format change without a migration test is rejected.
10. [AOS-SEC-019] **Accessibility gate.** Keyboard-only navigation, focus visibility, contrast checks and screen-reader semantics are tested on every desktop change (§10.2), not only at the end.
11. [AOS-SEC-020] **Benchmark hygiene.** Benchmarks run on a pinned host configuration (CPU governor, QEMU version, memory, background load) recorded in the run record. Results from different host configurations are never compared directly.
12. [AOS-SEC-021] **Autonomous-run continuity.** Each cycle ends with an updated handoff containing: current SHA, branch and worktree list, open decisions, quarantined tests, the metric table and the next task. A new agent session must be able to resume from the handoff alone.
13. [AOS-SEC-022] **Stop and pause conditions.** Pause and report, rather than continue, when: the gate cannot be made to pass without weakening a test; a change would touch a host disk or firmware; a metric regresses without an approved ADR; or repository state is unexpected and cannot be explained.
14. [AOS-SEC-023] **Decision log.** Every ADR carries a date, decision, evidence link and the revisit trigger. This makes the approved decisions in §22.1 auditable.
15. [AOS-SEC-024] **Idle-efficiency measurement.** Idle CPU and timer-wakeup counts are measured in QEMU as a proxy for power behavior (M-EFF-1). They are reported as proxies only, and physical power measurement is added only on the Phase 8 board.
16. [AOS-SEC-025] **Localization readiness.** Strings are externalized from the start, and the layout is tested with long strings and right-to-left text. No translation is required for the first release.

## 26.2 Specification, verification and release controls (former Appendix G)

1. [AOS-DOC-011] **Requirement ID scheme.** Every requirement uses `AOS-<AREA>-<NNN>`, where AREA is one of BOOT, KERN, PROC, IPC, CAP, STOR, DEV, NET, GFX, INST, UPD, PKG, OPS (operator), SEC, MEAS, EXP. IDs are never reused. Retired requirements keep their ID with status Approved for Deferral or Rejected. Traceability, commits and reports cite these IDs.
2. [AOS-DOC-012] **Glossary of canonical terms.** One glossary, owned by the Documentation and Traceability persona, defines Context, Provider, Workspace, Profile, Generation, Capability, Service, Operator and Experiment. Documents and code use these terms only as defined. A term used two ways is a defect, handled through the §0 conflict rule.
3. [AOS-DOC-013] **Testable-statement check.** Each requirement must state a condition, an actor or component, and an observable outcome. Requirements failing this check are rewritten before work starts. This is the mechanical test for "no ambiguities".
4. [AOS-DOC-014] **Dependency-ready definition.** A task is dependency-ready only when: its requirement IDs are Designed; its interface contracts are in the Registry; its required tests are written and failing; and its predecessor tasks are Verified. Work on a task that fails this check is rejected in planning.
5. [AOS-DOC-015] **Verify the verifier.** Gate scripts, test harnesses and fault injectors are themselves tested. Each gate has a known-bad input it must reject, and CI runs those negative cases. A gate that cannot fail is treated as broken.
6. [AOS-DOC-016] **Mutation testing for critical crates.** Capability checks, IPC authorization, ELF validation, manifest verification, update state machine and filesystem commit logic run mutation testing on each release candidate. Surviving mutants are either killed by a new test or recorded with a justification.
7. [AOS-DOC-017] **Host-side sanitizers and Miri.** Host-testable crates run under Miri for undefined behavior in unsafe code and under address and undefined-behavior sanitizers where the toolchain supports them. Failures block the merge gate.
8. [AOS-DOC-018] **Deterministic fault injection.** Every fault injector takes a seed, logs it, and can replay a failing run exactly. A failure without a replayable seed is not accepted as evidence.
9. [AOS-DOC-019] **Cross-profile conformance suite.** Core semantic services (capabilities, IPC, Context lifecycle, storage semantics, update semantics) have one shared conformance suite that every profile must pass. This is the mechanical guard against the "profile must not silently fork core semantics" rule in §3.1.
10. [AOS-DOC-020] **Executable documentation.** Code examples in the SDK and user guides are compiled and run in CI. A documented command that fails is a release blocker, not a documentation issue.
11. [AOS-DOC-021] **Versioning and release channels.** SDK, ABI and syscall versions follow semantic versioning, with a deprecation window stated in the Interface Registry. Release channels are defined as `dev` (every merge to `main`), `candidate` (passes the full gate on a tagged SHA) and `release` (passes §23 and Phase 9). Channels are labels in the release manifest; publishing any channel is an external action, covered by §20.5.
12. [AOS-DOC-022] **Supply-chain provenance target.** For each release, record the SLSA build-provenance level achieved, the SBOM format used, and the signing status of artifacts. The target level is an ADR decision, and the achieved level is reported honestly.
13. [AOS-DOC-023] **Privacy by default.** No telemetry, crash upload or network activity is enabled by default. Any diagnostic export is an explicit user action that shows exactly what will be sent. Logs and crash dumps are checked for secrets before export.
14. [AOS-DOC-024] **User-data export format.** Export of user data uses a documented, versioned, open format with a verifier. It is tested by export, reinstall and byte-level comparison, so a user can leave the system without a vendor tool.
15. [AOS-DOC-025] **Failure-mode catalog.** Each service keeps a short failure-mode table: failure, detection, containment, recovery, user-visible behavior, and the test that exercises it. It is the source for the §8.3 "bounded, diagnosable" requirement.
16. [AOS-DOC-026] **Time semantics.** Monotonic time, wall-clock time and virtual or guest time are distinct types in the API. Wall-clock adjustments never affect monotonic timers or scheduling. Tests cover suspend, clock steps and timer wraparound.
17. [AOS-DOC-027] **Research time budget.** Each research task has a time box stated in its plan. When the box expires, the agent records the decision on the best available evidence and lists what would change it. Open-ended research is a planning failure.
18. [AOS-DOC-028] **Autonomy metrics.** The handoff reports how many escalations were avoidable, meaning the answer was already in §22.1 or the repository policy. Repeated avoidable escalations are a process defect to fix in the handoff.
19. [AOS-DOC-029] **Reproducible review packet.** Each milestone produces a self-contained review packet: commit SHA, diff summary, requirement IDs, test results, benchmark results, logs, hashes and open risks. A reviewer can judge the milestone from the packet alone.

## 26.3 Operational controls (former Appendix I)

1. [AOS-DOC-030] **Consolidation pass before Phase 1.** Appendices E and G overlap with the body sections. Merge them into the relevant sections so each rule appears once. Duplicated rules drift apart, and the goal is meant to be read in full by a new agent session. The consolidated text keeps every rule and its ID.
2. [AOS-DOC-031] **Machine-readable status register.** Requirement status, metric values and decisions live in one structured file (for example TOML or YAML). Human-readable matrices and reports are generated from it, so they cannot disagree.
3. [AOS-SEC-026] **Security regression corpus.** Every fixed security or data-loss defect becomes a permanent test, with the original reproducer kept in the corpus. Corpus tests run on every merge, so a fixed defect cannot silently return.
4. [AOS-TEST-020] **Field-failure feedback loop.** Every crash or boot failure seen in CI, QEMU or a physical board produces a replayable seed or log and a regression test before the fix is merged.
5. [AOS-MEAS-005] **Per-phase performance budgets.** Each phase exit states the M-PERF and M-FOOT budgets it must hold, so performance is checked at each milestone instead of only at release.
6. [AOS-TEST-021] **Toolchain drift check.** The QEMU and EDK2 versions are pinned for the official run, and a second, newer QEMU version runs the boot and install suite as an informational job. Drift is detected before the pin is updated.
7. [AOS-DOC-032] **Generated interface documentation.** Syscall, IPC and package reference pages are generated from the Interface Registry, so they stay synchronized with the code and the contracts.
8. [AOS-UPD-011] **Offline recovery requirement.** Recovery mode must complete its diagnostics, generation selection and data export with no network. Any network-dependent recovery step is a defect.
9. [AOS-LIVE-012] **Live-mode default-deny network policy.** Live mode blocks outbound connections until the user enables networking for a specific purpose. This reduces exposure from the untrusted live environment.
10. [AOS-OPS-011] **Operator kill switch.** One user action revokes all operator capabilities and cancels pending operator actions, within a stated time bound measured in tests. The kill switch works when the operator is hung.
11. [AOS-INST-027] **Installer text-mode parity.** The text and serial installer offers every safety confirmation and every transaction-log entry that the graphical installer does. Parity is tested, so the fallback is never a weaker path.
12. [AOS-DOC-033] **Evidence dashboard.** A generated summary per release candidate shows requirement status, metric trends against baseline, open risks, quarantined tests and open owner decisions. It is produced from the status register (item 2), not edited by hand.

**Recommendation on further additions:** the goal has reached the point of diminishing returns. The next most valuable step is the consolidation in item 1, not more appendices. Future improvements should replace existing text rather than extend it.


# 27. Usefulness, security policy and support lifecycle (merged from former Appendix N)

Three gaps remained after v4.4. This appendix closes them.

1. [AOS-USE-001] **Usefulness measurement (new metric family M-USE).** The original request asks for usefulness to be quantified, and §3.3 covers only performance, footprint, reliability, security and efficiency. Add:
   - **M-USE-1 Task completion rate:** a fixed suite of everyday tasks (create and save a document, change a setting, connect to a network service, install and remove a package, recover from a failed update), each run by a scripted or human operator. Reported as success rate with the failure reasons.
   - **M-USE-2 Time to task:** median and p90 time for each task in M-USE-1, measured in the same way on each release candidate.
   - **M-USE-3 Recovery success for a non-expert:** the share of guided recovery runs that return the system to a known-good state without developer help.
   - **M-USE-4 Feature coverage against the release scope:** the share of §4.1 requirements Verified, reported per requirement area.
   Usefulness metrics follow the same rules as §3.3: fixed configuration, repeated runs, recorded variance, no changes to the task suite to improve results.
   Human-subject testing, where used, follows the owner's consent and data-handling rules, stores no personal data beyond the results, and is labeled as human-measured evidence distinct from automated evidence.

2. [AOS-SEC-027] **Vulnerability disclosure and incident response.** Before the first release, the project publishes a security policy in the repository that defines:
   - how to report a vulnerability privately, and the response time targets stated as commitments only where the owner can meet them;
   - a coordinated disclosure window, stated in the policy, with the rule that no public detail is released before a fix or the window expires, whichever comes first;
   - severity classification using the project's critical, high, medium and low definitions from the risk register;
   - an incident record template covering detection, containment, root cause, user impact, fix, verification and communication, linked to the regression corpus (§26.3, item 3);
   - the release process for a security update, which uses the update path in §12 and the same merge gate, with an expedited review that is still recorded.
   Reports are never requested or stored in chat, consistent with §12.

3. [AOS-REL-079] **Support lifecycle.** Define, per release channel and release:
   - the supported period, stated as a fixed duration from release (set by ADR);
   - which components receive security updates during that period, and how long security fixes are back-ported;
   - the end-of-life notice given to users, and the data-export path that must work after end of life (§26.2, item 14);
   - a deprecation rule for the SDK, ABI and syscall versions that matches the deprecation windows in §26.2, item 11.
   A release is not labeled "stable" until its support period is published.


# 28. User interface design specification (merged from former Appendices K and L)

This appendix sets the UI requirements that §10 leaves open. It defines what "modern" and "pixel-by-pixel" mean in testable terms. Visual taste is not a test, so every visual requirement below is backed by a measurement or a golden-image test.

### 28.1 Design principles

1. [AOS-UI-001] **Clarity over decoration.** Every surface shows its state, its available actions and its scope (Context, Workspace, or system). Ornament that does not carry meaning is removed.
2. [AOS-UI-002] **Consistency through tokens.** All colors, type sizes, spacing, radii, elevations, durations and easings come from one versioned token set (K.3). No component hard-codes a visual value.
3. [AOS-UI-003] **Responsive to real displays.** The UI adapts to pixel density, scale factor, orientation and input method (pointer, touch, pen, keyboard) without separate code paths for each device class where a single layout can serve both.
4. [AOS-UI-004] **Accessible by default.** Accessibility is a property of every component, not a later layer (K.6).
5. [AOS-UI-005] **Calm motion.** Motion explains a change in state. It is short, interruptible, and disabled when the user requests reduced motion.
6. [AOS-UI-006] **Honest rendering.** The UI never shows a state the system has not confirmed. A pending action looks pending, not done.

### 28.2 Pixel grid and display model

- [AOS-UI-007] **Base unit:** 4 device-independent pixels (dp). All spacing and component sizes are multiples of 4 dp, with an 8 dp grid for layout and 4 dp for fine adjustments.
- [AOS-UI-008] **Scale factor:** The UI renders at the display's scale factor (1x, 1.25x, 1.5x, 2x and fractional scales as supported). At every scale, the rendered size of a component is the dp size times the scale factor, rounded to whole device pixels with a stated rounding rule, so that 1-pixel lines stay crisp.
- [AOS-UI-009] **Reference displays for pixel specifications:** 1920×1080 at 1x, 2560×1440 at 1x and 1.25x, 3840×2160 at 1.5x and 2x. Every component specification is given as exact device pixels at each reference display, not only in dp.
- [AOS-UI-010] **Typography rendering:** Text uses subpixel-aware or grayscale antialiasing as chosen by the display profile. Hinting and baseline rules are defined per font size so that text metrics are the same across runs.
- [AOS-UI-011] **Pixel-exact rule:** A component is pixel-exact when its golden image at each reference display matches the specification within a zero-pixel tolerance for geometry and within a stated tolerance for antialiased edges (proposed: ΔE ≤ 2 in CIELAB, to be confirmed by ADR).

### 28.3 Design tokens

One token file, versioned and machine-readable, is the single source of visual values.

- [AOS-UI-012] **Color:** semantic roles (surface, surface-raised, text-primary, text-secondary, accent, focus, success, warning, danger, info, scrim), each defined for light, dark and high-contrast themes. Raw palette values are referenced only by the token file.
- [AOS-UI-013] **Typography:** one primary typeface family and one monospace family, both open-licensed and shipped in the system image with their license files. A type scale of fixed steps (for example 12, 14, 16, 20, 24, 32, 40 dp) with defined line heights and weights. Dynamic text scaling from 100% to at least 200% without clipping or overlap.
- [AOS-UI-014] **Spacing and sizing:** the 4/8 dp scale above. Minimum touch target 44×44 dp; minimum pointer target 24×24 dp.
- [AOS-UI-015] **Shape:** a radius scale (0, 4, 8, 12, 16 dp) assigned by component role, not chosen per component.
- [AOS-UI-016] **Elevation:** three levels defined by shadow parameters and surface tint, not by ad hoc shadows.
- [AOS-UI-017] **Motion:** duration tokens (fast 120 ms, standard 200 ms, emphasized 280 ms) and easing curves defined as cubic Bézier parameters.
- [AOS-UI-018] **Iconography:** one open-licensed, vector icon set on a 24 dp grid with a 2 dp stroke at 1x, shipped as vector assets and rasterized per scale factor.

### 28.4 Modern visual language

"Modern" is defined as a set of measurable properties, so the design can be judged and tested:

- [AOS-UI-019] Vector-first: every icon, shape and chrome element is resolution-independent.
- [AOS-UI-020] Layered surfaces: content, raised controls and overlays are distinguished by the elevation tokens and the surface tint, with no mismatched shadows.
- [AOS-UI-021] Adaptive theme: light, dark and high-contrast themes, following the system preference and switchable by the user, with the transition animated within the standard duration token.
- [AOS-UI-022] Native-feeling materials are optional. Any blur or translucency effect is disabled automatically when the rendering path is software-only and the frame budget (K.7) would be exceeded.
- [AOS-UI-023] Consistent corner radii, spacing and type across all first-party applications, so the platform reads as one system.

The visual direction (palette, typeface and icon set) is selected by a design ADR with at least two candidate directions evaluated against the criteria in K.5 to K.7, on the reference profile. No direction is adopted on personal preference alone.

### 28.5 Accessibility and legibility requirements

- [AOS-UI-024] Text contrast: at least 4.5:1 for body text and 3:1 for large text and UI components, measured against the WCAG 2.2 AA definitions. High-contrast theme meets 7:1 for body text.
- [AOS-UI-025] Focus: a visible focus indicator on every focusable element, with at least 3:1 contrast against adjacent colors and not dependent on color alone.
- [AOS-UI-026] Keyboard: every interaction reachable and operable from the keyboard, with a documented shortcut set and no keyboard traps.
- [AOS-UI-027] Screen reader: every control exposes name, role, state and value through the Semantic Graph (§3.1.1). Reading order follows the logical order.
- [AOS-UI-028] Reduced motion: when requested, durations collapse to 0 ms for non-essential motion and no parallax or looping animation runs.
- [AOS-UI-029] Text scale: the layout reflows at 200% text scale without loss of content or function.
- [AOS-UI-030] Captions, and alternative text for any image content, are required in first-party applications.

### 28.6 Performance and smoothness

- [AOS-UI-031] Target frame time: 16.7 ms per frame (60 fps) for standard interaction at the reference display, measured on the reference profile. The software renderer's achieved rate is reported as a measurement, not assumed.
- [AOS-UI-032] Input-to-photon latency: measured where the profile supports it; on QEMU it is reported as a proxy from input event to frame submission.
- [AOS-UI-033] Idle redraw: no redraw without a damage region. Idle GPU and CPU use is included in M-EFF-1.
- [AOS-UI-034] Animation budget: no animation may cause a frame to exceed the budget; if it would, the animation is simplified or skipped and the event is logged.

### 28.7 Verification

- [AOS-UI-035] **Golden-image tests:** every shipped component and screen has golden images at each reference display and each theme, generated from pinned fonts, pinned renderer and pinned color profile. CI fails on any unexplained pixel difference beyond the tolerance in K.2.
- [AOS-UI-036] **Token conformance:** a check fails if any first-party component uses a visual value that is not a token.
- [AOS-UI-037] **Contrast and target-size checks:** automated checks against K.5 for every theme.
- [AOS-UI-038] **Accessibility tree tests:** every screen's Semantic Graph output is validated for names, roles, focus order and state.
- [AOS-UI-039] **Scale and reflow tests:** each screen rendered at 100%, 150%, 200% text scale and at the minimum and maximum supported window sizes, with no clipping or overlap detected by layout assertions.
- [AOS-UI-040] **Usability checks:** a fixed task script (for example: open a file, change a setting, install a package) run by keyboard only and by pointer only, with task success and time recorded as metrics. These are measured, not argued.
- [AOS-UI-041] **Design review packet:** each visual change ships with its golden images, token diff and accessibility report, per §26.2, item 19.

### 28.8 Applications and shell

- [AOS-UI-042] Each first-party application uses the same token set and the same component library. No application ships its own visual system.
- [AOS-UI-043] The shell (launcher, task switcher, status area, notifications) follows the same tokens and is covered by the same golden-image and accessibility tests.
- [AOS-UI-044] The installer, live-mode indicator and recovery screens use the same token set. The text-mode fallback (§26.3, item 11) uses the same wording and the same confirmation logic, though it has no visual styling.

1. [AOS-UI-045] **Design-system ownership.** One persona (Graphics & Compositor Engineer with a design lead role) owns the token file. Changes to tokens are reviewed like interfaces (§8.4), because a token change affects every screen.
2. [AOS-UI-046] **Font and icon license audit.** Every bundled font and icon is recorded in the license register with its redistribution terms, and the audit runs on each release (§26.1, item 2).
3. [AOS-UI-047] **Rendering-engine determinism.** Golden-image generation runs with fixed fonts, fixed hinting, fixed color profile and fixed rounding, so the same input yields identical pixels on every run.
4. [AOS-UI-048] **Visual regression on every merge.** Golden-image comparison is part of the merge gate for any change that touches a component or token (§20.3).
5. [AOS-UI-049] **Localization layout tests.** Screens are tested with the longest supported strings and with right-to-left layout, so that text expansion does not break the pixel-exact specifications.


# 29. Requirement register (area-level IDs)

Each requirement area has a stable prefix from the §26.2 scheme. Item-level IDs (`AOS-<AREA>-<NNN>`) are assigned to each requirement when it is first worked on, and are recorded in the status register (§26.2, item 2). Until then, cite the area ID and the section number. Area IDs are never reused.

| Area ID | Requirement area | Body section(s) |
|---|---|---|
| AOS-ARCH | Architecture, semantic separations, profile rules | §3.1 |
| AOS-BOOT | Firmware, boot chain, removable media, boot artifacts | §5.1 to §5.4 |
| AOS-KERN | Kernel privilege boundary, SBI, Device Tree and ACPI | §5.2, §8 |
| AOS-PROC | Native processes, ELF loader, scheduler, lifecycle | §8.1, §8.2 |
| AOS-IPC | IPC, capabilities transfer, service discovery | §8.3, §8.4 |
| AOS-CAP | Capability model and enforcement | §3.1.2 |
| AOS-STOR | Persistent filesystem, live and installed storage | §11.2, §11.3 |
| AOS-DEV | VirtIO, USB, input, display devices, Device Graph | §9 |
| AOS-NET | Networking and TLS | §11.1 |
| AOS-GFX | Graphics, compositor, shell, essential applications | §10 |
| AOS-UI | Design tokens, pixel and accessibility specification | §28 |
| AOS-INST | Installer and installed-system first boot | §7 |
| AOS-LIVE | Live mode | §6 |
| AOS-UPD | Update lifecycle, health commit, recovery | §12 |
| AOS-PKG | Packages, SDK, developer workflow | §13 |
| AOS-OPS | LLM operator | §11.4 |
| AOS-SEC | Security policy, threat model, unsafe code, claims wording | §3.1.2, §26.1, §27 |
| AOS-MEAS | Metrics, benchmarks, non-regression | §3.3, §3.4 |
| AOS-USE | Usefulness metrics | §27 |
| AOS-TEST | Test and qualification program | §16 |
| AOS-EXP | Experimental program | §17 |
| AOS-AGENT | Agent orchestration and personas | §18 |
| AOS-GIT | Git, branch, worktree and merge protocol | §20 |
| AOS-DOC | Documentation, evidence and reporting | §21, §26.2 |
| AOS-REL | Release labels, lifecycle and channels | §4.3, §26.2, §27 |

**Rules for this register:** a new requirement joins an existing area or gets a new area through an ADR. Area IDs cannot be retired. Requirements that move between sections keep their ID.


# Appendix A — Research findings and implications

These are research leads and engineering constraints, not claims that the local project implements the related standards.

1. **QEMU `virt`** is a suitable initial virtual reference platform: generic RV32GC and RV64GC harts, CLINT, PLIC, UART, RTC, SiFive test device, VirtIO-MMIO, and a generic PCIe host bridge. It generates a Device Tree Blob by default; guest software must discover devices from it. Appropriate for repeatable tests; not physical-board evidence.
2. **OpenSBI** is a practical M-mode firmware and SBI provider for QEMU. The kernel negotiates the SBI functionality it needs.
3. **EDK2** provides a RISC-V QEMU `virt` UEFI path as an S-mode payload over M-mode firmware such as OpenSBI. Firmware version, pflash layout and support status are pinned inputs.
4. **RISC-V UEFI removable media** uses `\EFI\BOOT\BOOTRISCV64.EFI`. A correct file name does not guarantee USB firmware support; test enumeration and controller drivers.
5. **RISC-V UEFI handoff** has architecture-specific requirements, including a boot-hart identity protocol.
6. **SBI support is feature-negotiated.** Confirm the ratified specification version and implement the exact extension matrix for the selected profile.
7. **Pin a ratified RISC-V ABI.** The psABI site exposes a November 2026 2.0-rc0 development snapshot; do not make a pre-release ABI the binary contract without an isolated, deliberate decision.
8. **Physical RISC-V boards are not interchangeable.** Boot ROM, SPL, U-Boot or EDK2, USB boot, Device Tree, display, GPU and peripherals vary, even within families. Select by upstream support and available hardware.
9. **EDK2 and QEMU can model a full test machine** including VirtIO GPU, xHCI with USB keyboard, RNG, VirtIO networking and block storage, suitable for live-USB and install-to-disk qualification.

# Appendix B — Primary references

Check current versions and status before implementation. These are starting points, not substitutes for normative text.

- QEMU RISC-V system documentation: https://www.qemu.org/docs/master/system/target-riscv.html
- QEMU RISC-V `virt` machine: https://www.qemu.org/docs/master/system/riscv/virt.html
- OpenSBI QEMU `virt` platform: https://github.com/riscv-software-src/opensbi/blob/master/docs/platform/qemu_virt.md
- TianoCore EDK2 RISC-V `virt`: https://github.com/tianocore/edk2/blob/master/OvmfPkg/RiscVVirt/README.md
- RISC-V Boot and Runtime Services: https://docs.riscv.org/reference/brs/
- RISC-V SBI specification: https://docs.riscv.org/reference/sbi/
- RISC-V SBI Hart State Management: https://docs.riscv.org/reference/sbi/ext-hsm.html
- RISC-V UEFI protocol: https://docs.riscv.org/reference/platform-software/uefi/
- UEFI Specification, Boot Manager: https://uefi.org/specs/UEFI/2.11/03_Boot_Manager.html
- UEFI Specification, Media Access: https://uefi.org/specs/UEFI/2.11/13_Protocols_Media_Access.html
- RISC-V ELF psABI: https://riscv-non-isa.github.io/riscv-elf-psabi-doc/
- RISC-V privileged architecture: https://docs.riscv.org/reference/isa/priv/
- Ubuntu RISC-V QEMU reference: https://ubuntu.com/hardware/docs/boards/how-to/ubuntu_supported/qemu-riscv/
- Debian RISC-V notes: https://wiki.debian.org/RISC-V/
- RISC-V International developer boards: https://riscv.org/developers/boards/
- ISO/IEC 25010, NIST SP 800-53, FIPS 140-3, Common Criteria, ECSS-E-ST-40C, ECSS-Q-ST-80C, DO-178C, IEC 61508, SLSA, SPDX, CycloneDX: obtain the current official versions from their publishers before mapping.

# Appendix C — Change log

Version 5.0 consolidates the v3.0 to v4.5 rounds. It changes structure, not requirements.

1. Former Appendix D (owner decisions) is now §22.1, with §22 approvals applied.
2. Former Appendices E, G and I are now §26. Former Appendix N is now §27. Former Appendices K and L are now §28.
3. Former change-log appendices (C, F, H, J, M, O) are replaced by this single log. The v3.0 to v4.5 history is in the repository's version history.
4. Rule text, requirement IDs and metric IDs are kept. Cross-references that said "Appendix E", "Appendix G", "Appendix I", "Appendix K", "Appendix L" or "Appendix N" should be read as §26, §26, §26, §28, §28 and §27 respectively.
5. Duplicate statements between the body and the merged sections were not removed in this pass. A line-level deduplication should follow in a later review, with a check that every requirement ID appears once.
6. Version label updated to 5.0.

# Appendix C addendum — v5.1

1. Added §29, the requirement register with 23 area-level IDs mapped to body sections. This is a partial step toward item-level IDs. Item-level IDs are still not assigned.
2. Still open: semantic deduplication across sections, and item-level ID assignment. Both need a full read of the body, so they are scheduled as a separate pass.
3. Version label updated to 5.1.


# Appendix C addendum — v5.2

1. Assigned item-level IDs to §3 and §4 (27 requirements, IDs in square brackets, e.g. `[AOS-ARCH-001]`). Added the `AOS-ARCH` area to the §29 register.
2. Still open: item-level IDs and semantic deduplication for §5 to §28. These sections should be processed one at a time, with a check after each that no requirement is lost.
3. Version label updated to 5.2.

# Appendix C addendum — v6.0 (final)

1. Assigned item-level IDs `[AOS-<AREA>-NNN]` to every requirement item in §5 to §28 (371 IDs in total, including the 27 from v5.2). Each ID is unique. Area assignments follow the §29 register.
2. Verified that the ID pass changed no requirement text: after removing the IDs, the file differs from v5.2 only in its version label.
3. Known limitations of this final version:
   - Semantic deduplication across sections is not done. Some rules still appear in more than one place. Each is traceable to its ID, so duplicates can be merged in a later review without losing rules.
   - Area assignments in §26 (former improvement lists) are provisional and should be reviewed by the owner.
   - Checklist items in §23 carry IDs, but a checklist item is a verification step, not a requirement; its ID is for traceability only.
   - Some §5 to §28 items are procedural (for example, per-cycle steps in §18.3) and are tagged for traceability.
   - The ID uniqueness check was run on the file. The register (§29) still lists areas only, not per-ID entries; the status register (§26.2, item 2) is the place for per-ID status and is not yet generated.
4. Version label: 6.0 (final).
