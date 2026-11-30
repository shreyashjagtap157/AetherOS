# Contributing

## Licensing and contribution status

This repository currently has no root software licence or contributor-rights policy. Until the project owner publishes explicit terms, it is **review-only**: no code, documentation, driver, firmware, design-asset or other pull requests are being accepted. Public visibility does not grant permission to reuse, redistribute or create derivative works.

Architecture feedback is welcome through GitHub issues/discussions. Describe the exact document, requirement, source revision and evidence involved. Do not include credentials, private signing keys, personal data or production-device details.

## Useful review areas

- RISC-V64 boot and architecture boundaries.
- Kernel memory safety, isolation and capability lifecycle.
- Device/driver interfaces, interrupt and DMA safety.
- Secure boot, update, recovery and rollback design.
- Resource budgets, power/thermal constraints and profile consistency.
- Traceability from user requirements and RFCs to implementation and tests.

Do not describe QEMU qualification as physical-hardware qualification or partial subsystem tests as complete OS readiness.

## AI-assisted review disclosure

Disclose AI tools/models where practical, which parts they assisted with, and what human verification was performed. Reviewers remain accountable for all claims and references. Do not submit fabricated evidence, generated bulk content or unverified safety/security assertions.