@echo off
"C:\Program Files\qemu\qemu-system-riscv64.exe" -machine virt -m 128M -bios default -kernel "C:\Users\siddh\Downloads\ABC\AetherOS/reference/crates/aether-arch-riscv64/target/riscv64gc-unknown-none-elf/release/aether-arch-riscv64" -nographic -serial stdio -monitor none > "C:\Users\siddh\Downloads\ABC\AetherOS/qemu_nodtb.log" 2>&1
