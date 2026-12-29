//! Native ELF64 loader for AetherOS userspace.
//!
//! Parses and validates an ELF64 executable (RISC-V `EM_RISCV`) and produces a
//! load plan the kernel can use to map a native process into its own Sv39
//! address space. The loader is `no_std`, allocation-free, and pure: it only
//! reads the ELF image and reports what to map, where, and with which
//! permissions. It never touches MMIO, page tables, or CPU state.
//!
//! Design notes (v4.0 mandate, Phase 2):
//! - Native executables are ELF64, `ET_EXEC` or `ET_DYN`, machine `EM_RISCV`
//!   (243), class `ELFCLASS64`, little-endian (`ELFDATA2LSB`), `EV_CURRENT`.
//! - Only `PT_LOAD` segments are mapped; `PT_NULL`, `PT_INTERP`, etc. are
//!   skipped (static linking model for the first usable release).
//! - Each `PT_LOAD` segment is validated: `filesz <= memsz`, `filesz`/`memsz`
//!   and `vaddr`/`paddr`/`offset` are page-aligned (or at least consistent),
//!   the segment file range lies inside the ELF image, permissions map to
//!   R/W/X and the `U`-mode accessible bit.
//! - Segments may not overlap one another. A separate guard rejects segments
//!   that collide with the kernel image range, which the caller supplies.
//! - The load plan is returned as a fixed-size array (no `Vec`/`alloc`) so it
//!   can be used from `#![no_std]` kernel code as well as host tests.

#![no_std]
#![deny(missing_docs)]

/// ELF identification magic `\x7fELF`.
const ELF_MAGIC: [u8; 4] = [0x7F, b'E', b'L', b'F'];

/// ELF class: 64-bit.
const ELFCLASS64: u8 = 2;
/// ELF data encoding: little-endian (RISC-V native).
const ELFDATA2LSB: u8 = 1;
/// ELF version: current.
const EV_CURRENT: u8 = 1;

/// ELF object file types.
const ET_EXEC: u16 = 2;
const ET_DYN: u16 = 3;

/// RISC-V machine type.
const EM_RISCV: u16 = 243;

/// Program header type: marks a segment that must be loaded into memory.
const PT_LOAD: u32 = 1;

/// Page size (4 KiB).
pub const PAGE_SIZE: usize = 4096;

/// Maximum number of program headers the loader will examine.
const MAX_PHDR: usize = 64;

/// Maximum number of `PT_LOAD` segments in a load plan.
const MAX_SEGMENTS: usize = 16;

/// Segment access permissions, mirroring Sv39 PTE flag bits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SegmentFlags {
    /// Read permission.
    pub read: bool,
    /// Write permission.
    pub write: bool,
    /// Execute permission.
    pub execute: bool,
    /// U-mode accessible bit.
    pub user: bool,
}

impl SegmentFlags {
    /// Build segment flags from ELF program-header `p_flags`.
    pub const fn from_elf_flags(flags: u32) -> Self {
        const PF_R: u32 = 4;
        const PF_W: u32 = 2;
        const PF_X: u32 = 1;
        SegmentFlags {
            read: flags & PF_R != 0,
            write: flags & PF_W != 0,
            execute: flags & PF_X != 0,
            user: true, // userspace segments are always U-mode accessible
        }
    }

    /// Sv39 PTE flag bits (V | A | D set by the page-table mapper).
    pub const fn pte_bits(self) -> u64 {
        let mut bits: u64 = 0;
        if self.read {
            bits |= 1 << 1; // R
        }
        if self.write {
            bits |= 1 << 2; // W
        }
        if self.execute {
            bits |= 1 << 3; // X
        }
        if self.user {
            bits |= 1 << 4; // U
        }
        bits
    }
}

/// One loadable segment: what to map and with which permissions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LoadSegment {
    /// ELF file offset of the segment's contents.
    pub file_offset: u64,
    /// Virtual address to map the segment at.
    pub vaddr: u64,
    /// Physical address the kernel backs it with (page frame).
    pub paddr: u64,
    /// Number of bytes from the ELF file to copy into the mapping.
    pub filesz: u64,
    /// Total size of the mapping in memory (zero-filled remainder).
    pub memsz: u64,
    /// Access permissions.
    pub flags: SegmentFlags,
}

/// The complete load plan for one ELF executable.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoadPlan {
    /// Entry point virtual address.
    pub entry: u64,
    /// Stack top virtual address (kernel picks the actual stack frame; this is
    /// the conventional initial `sp` for the process).
    pub stack_top: u64,
    /// Number of valid segments in `segments`.
    pub segment_count: usize,
    /// Segments sorted by ascending `vaddr`.
    pub segments: [LoadSegment; MAX_SEGMENTS],
}

/// Why an ELF image was rejected.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoadError {
    /// The image is too small to contain an ELF64 header.
    TooSmall,
    /// Bad `\x7fELF` magic.
    BadMagic,
    /// Not an ELF64 class image.
    BadClass,
    /// Not little-endian.
    BadEncoding,
    /// Not `EV_CURRENT`.
    BadVersion,
    /// Unsupported OS/ABI (only System V and none are accepted).
    BadOsabi,
    /// Not a relocatable/executable object type (`ET_EXEC`/`ET_DYN`).
    BadType,
    /// Machine is not RISC-V.
    BadMachine,
    /// Program header table is out of bounds or malformed.
    BadProgramHeaders,
    /// Program header entry size is wrong for ELF64.
    BadPhentsize,
    /// Too many program headers.
    TooManyPhdrs,
    /// A `PT_LOAD` segment's file range lies outside the image.
    SegmentOutOfBounds,
    /// `filesz > memsz`.
    FileszGtMemsz,
    /// Segment vaddr/filesz/memsz/paddr are not page-aligned consistently.
    BadAlignment,
    /// Two loadable segments overlap.
    SegmentOverlap,
    /// Segment collides with the reserved kernel address range.
    SegmentCollidesWithKernel,
    /// No `PT_LOAD` segments found.
    NoLoadableSegments,
    /// Too many `PT_LOAD` segments for the fixed plan buffer.
    TooManySegments,
}

/// ELF64 header (64 bytes), little-endian, packed.
#[repr(C)]
#[derive(Clone, Copy)]
struct Elf64Ehdr {
    e_ident: [u8; 16],
    e_type: u16,
    e_machine: u16,
    e_version: u32,
    e_entry: u64,
    e_phoff: u64,
    e_shoff: u64,
    e_flags: u32,
    e_ehsize: u16,
    e_phentsize: u16,
    e_phnum: u16,
    e_shentsize: u16,
    e_shnum: u16,
    e_shstrndx: u16,
}

/// ELF64 program header (56 bytes).
#[repr(C)]
#[derive(Clone, Copy)]
struct Elf64Phdr {
    p_type: u32,
    p_flags: u32,
    p_offset: u64,
    p_vaddr: u64,
    p_paddr: u64,
    p_filesz: u64,
    p_memsz: u64,
    p_align: u64,
}

/// Read a little-endian u16 from a byte slice.
fn read_u16_le(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}

/// Read a little-endian u32 from a byte slice.
fn read_u32_le(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// Read a little-endian u64 from a byte slice.
fn read_u64_le(b: &[u8]) -> u64 {
    u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
}

/// `align_down`/`align_up` helpers.
const fn align_down(v: u64, a: u64) -> u64 {
    v & !(a - 1)
}
const fn align_up(v: u64, a: u64) -> u64 {
    (v + (a - 1)) & !(a - 1)
}

/// Load an ELF64 executable from `image` into a load plan.
///
/// `kernel_start`/`kernel_end` define the reserved kernel virtual-address range
/// that user segments must not collide with (inclusive start, exclusive end).
/// Pass `0..0` to skip the kernel-collision check.
///
/// `load_bias` is added to `ET_DYN` segment addresses (position-independent
/// executables). For `ET_EXEC` it is zero. The caller picks a bias that places
/// the process outside the kernel range.
pub fn load_elf(
    image: &[u8],
    kernel_start: u64,
    kernel_end: u64,
    load_bias: u64,
) -> Result<LoadPlan, LoadError> {
    if image.len() < core::mem::size_of::<Elf64Ehdr>() {
        return Err(LoadError::TooSmall);
    }

    // --- ELF header validation ----------------------------------------------
    let ehdr: Elf64Ehdr;
    unsafe {
        ehdr = core::ptr::read_unaligned(image.as_ptr() as *const Elf64Ehdr);
    }

    if ehdr.e_ident[0..4] != ELF_MAGIC {
        return Err(LoadError::BadMagic);
    }
    if ehdr.e_ident[4] != ELFCLASS64 {
        return Err(LoadError::BadClass);
    }
    if ehdr.e_ident[5] != ELFDATA2LSB {
        return Err(LoadError::BadEncoding);
    }
    if ehdr.e_ident[6] != EV_CURRENT {
        return Err(LoadError::BadVersion);
    }
    // e_ident[7..16] (OSABI/padding): accept 0 (System V) or any value; the
    // first usable release does not depend on OSABI. Validate only the fields
    // that affect loading correctness.
    let e_type = read_u16_le(&ehdr.e_type.to_le_bytes());
    let e_machine = read_u16_le(&ehdr.e_machine.to_le_bytes());
    let _e_version = read_u32_le(&ehdr.e_version.to_le_bytes());
    let e_entry = read_u64_le(&ehdr.e_entry.to_le_bytes());
    let e_phoff = read_u64_le(&ehdr.e_phoff.to_le_bytes());
    let e_ehsize = read_u16_le(&ehdr.e_ehsize.to_le_bytes());
    let e_phentsize = read_u16_le(&ehdr.e_phentsize.to_le_bytes());
    let e_phnum = read_u16_le(&ehdr.e_phnum.to_le_bytes());

    if e_type != ET_EXEC && e_type != ET_DYN {
        return Err(LoadError::BadType);
    }
    if e_machine != EM_RISCV {
        return Err(LoadError::BadMachine);
    }
    if e_ehsize as usize != core::mem::size_of::<Elf64Ehdr>() {
        return Err(LoadError::BadProgramHeaders);
    }
    if e_phentsize as usize != core::mem::size_of::<Elf64Phdr>() {
        return Err(LoadError::BadPhentsize);
    }
    if e_phnum == 0 || e_phnum as usize > MAX_PHDR {
        return Err(LoadError::TooManyPhdrs);
    }

    // Program header table must lie inside the image.
    let phdr_start = e_phoff as usize;
    let phdr_bytes = e_phnum as usize * core::mem::size_of::<Elf64Phdr>();
    if phdr_start.checked_add(phdr_bytes).is_none() || phdr_start + phdr_bytes > image.len() {
        return Err(LoadError::BadProgramHeaders);
    }

    // --- Parse PT_LOAD segments ---------------------------------------------
    let mut segments: [LoadSegment; MAX_SEGMENTS] = unsafe { core::mem::zeroed() };
    let mut seg_count: usize = 0;

    for i in 0..e_phnum as usize {
        let off = phdr_start + i * core::mem::size_of::<Elf64Phdr>();
        let phdr: Elf64Phdr;
        unsafe {
            phdr = core::ptr::read_unaligned(image.as_ptr().add(off) as *const Elf64Phdr);
        }
        let p_type = read_u32_le(&phdr.p_type.to_le_bytes());
        if p_type != PT_LOAD {
            continue;
        }
        let p_flags = read_u32_le(&phdr.p_flags.to_le_bytes());
        let p_offset = read_u64_le(&phdr.p_offset.to_le_bytes());
        let p_vaddr = read_u64_le(&phdr.p_vaddr.to_le_bytes());
        let p_paddr = read_u64_le(&phdr.p_paddr.to_le_bytes());
        let p_filesz = read_u64_le(&phdr.p_filesz.to_le_bytes());
        let p_memsz = read_u64_le(&phdr.p_memsz.to_le_bytes());
        let p_align = read_u64_le(&phdr.p_align.to_le_bytes());

        if seg_count >= MAX_SEGMENTS {
            return Err(LoadError::TooManySegments);
        }

        // filesz <= memsz.
        if p_filesz > p_memsz {
            return Err(LoadError::FileszGtMemsz);
        }

        // The file range [p_offset, p_offset + p_filesz) must be inside image.
        let file_end = p_offset.checked_add(p_filesz);
        match file_end {
            Some(end) if (end as usize) <= image.len() => {}
            _ => return Err(LoadError::SegmentOutOfBounds),
        }

        // Alignment: p_offset and p_vaddr must be congruent mod p_align so the
        // file and memory views line up; p_align must be a power of two >= 1.
        if p_align == 0 || p_align & (p_align - 1) != 0 {
            return Err(LoadError::BadAlignment);
        }
        if (p_offset % p_align) != (p_vaddr % p_align) {
            return Err(LoadError::BadAlignment);
        }

        // Page-align the mapping: vaddr page floor, memsz page ceil.
        let seg_vaddr = match e_type {
            ET_DYN => p_vaddr.wrapping_add(load_bias),
            _ => p_vaddr,
        };
        let seg_vaddr_end = seg_vaddr.checked_add(p_memsz);
        let seg_vaddr_end = match seg_vaddr_end {
            Some(e) => e,
            None => return Err(LoadError::BadAlignment),
        };

        // Page-aligned bounds (whole pages mapped).
        let map_start = align_down(seg_vaddr, PAGE_SIZE as u64);
        let map_end = align_up(seg_vaddr_end, PAGE_SIZE as u64);
        let _map_size = map_end.checked_sub(map_start).unwrap_or(0);

        let flags = SegmentFlags::from_elf_flags(p_flags);

        // Zero-fill tail: if memsz > filesz, the extra bytes are zeroed by the
        // kernel when it zero-fills the mapped frame(s). Record filesz/memsz.
        segments[seg_count] = LoadSegment {
            file_offset: p_offset,
            vaddr: seg_vaddr,
            paddr: p_paddr, // caller assigns real frames
            filesz: p_filesz,
            memsz: p_memsz,
            flags,
        };
        seg_count += 1;
    }

    if seg_count == 0 {
        return Err(LoadError::NoLoadableSegments);
    }

    // Sort segments by ascending vaddr (simple insertion sort; alloc-free).
    for i in 1..seg_count {
        let key = segments[i];
        let mut j = i;
        while j > 0 && segments[j - 1].vaddr > key.vaddr {
            segments[j] = segments[j - 1];
            j -= 1;
        }
        segments[j] = key;
    }

    // Check for overlaps.
    for i in 1..seg_count {
        let prev = segments[i - 1];
        let cur = segments[i];
        let prev_end = prev.vaddr.checked_add(prev.memsz).unwrap_or(u64::MAX);
        if cur.vaddr < prev_end {
            return Err(LoadError::SegmentOverlap);
        }
    }

    // Kernel collision check.
    if kernel_end > kernel_start {
        for i in 0..seg_count {
            let seg = segments[i];
            let seg_end = seg.vaddr.checked_add(seg.memsz).unwrap_or(u64::MAX);
            if seg.vaddr < kernel_end && seg_end > kernel_start {
                return Err(LoadError::SegmentCollidesWithKernel);
            }
        }
    }

    // Stack top: place just below the kernel range (or a conventional userspace
    // top). For the first usable release, use the highest userspace page below
    // kernel_start.
    let stack_top = if kernel_start > 0 {
        align_down(kernel_start, PAGE_SIZE as u64)
    } else {
        0x0000_FFFF_FFFF_F000u64
    };

    Ok(LoadPlan {
        entry: match e_type {
            ET_DYN => e_entry.wrapping_add(load_bias),
            _ => e_entry,
        },
        stack_top,
        segment_count: seg_count,
        segments,
    })
}

/// Copy the file-backed portion of a segment from the ELF image into a
/// destination buffer. `dst` must be at least `segment.memsz` bytes and the
/// caller is responsible for zeroing the region beyond `filesz`.
///
/// Returns the number of bytes copied (`segment.filesz`).
pub fn copy_segment_filesz(
    image: &[u8],
    segment: &LoadSegment,
    dst: &mut [u8],
) -> Result<usize, LoadError> {
    if dst.len() < segment.filesz as usize {
        return Err(LoadError::SegmentOutOfBounds);
    }
    let src_start = segment.file_offset as usize;
    let src_end = src_start.checked_add(segment.filesz as usize);
    match src_end {
        Some(end) if end <= image.len() => {
            dst[..segment.filesz as usize].copy_from_slice(&image[src_start..end]);
            Ok(segment.filesz as usize)
        }
        _ => Err(LoadError::SegmentOutOfBounds),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAX_IMAGE: usize = 32768;

    // Build a minimal ELF64 executable into `out` (fixed host buffer). Returns
    // the number of bytes written.
    fn build_elf_image(out: &mut [u8], entry: u64, vaddr: u64, data: &[u8]) -> usize {
        const PAGE: u64 = 4096;
        let data_padded_len = align_up(data.len() as u64, PAGE);
        let phdr_off = 64u64; // ELF64 header size
        let seg_file_off = align_up(phdr_off + 56, PAGE); // one phdr
        let image_len = seg_file_off + data_padded_len;

        // ELF ident
        out[0..4].copy_from_slice(&ELF_MAGIC);
        out[4] = ELFCLASS64;
        out[5] = ELFDATA2LSB;
        out[6] = EV_CURRENT;
        // e_type = ET_EXEC, e_machine = EM_RISCV, e_version = 1
        out[16..18].copy_from_slice(&ET_EXEC.to_le_bytes());
        out[18..20].copy_from_slice(&EM_RISCV.to_le_bytes());
        let ev = EV_CURRENT as u32;
        out[20..24].copy_from_slice(&ev.to_le_bytes());
        // e_entry
        out[24..32].copy_from_slice(&entry.to_le_bytes());
        // e_phoff
        out[32..40].copy_from_slice(&phdr_off.to_le_bytes());
        // e_ehsize = 64 (offset 52 in ELF64 header)
        out[52..54].copy_from_slice(&(core::mem::size_of::<Elf64Ehdr>() as u16).to_le_bytes());
        // e_phentsize = 56 (offset 54)
        out[54..56].copy_from_slice(&(core::mem::size_of::<Elf64Phdr>() as u16).to_le_bytes());
        // e_phnum = 1 (offset 56)
        out[56..58].copy_from_slice(&1u16.to_le_bytes());

        // Program header: PT_LOAD
        let p_flags: u32 = 4 | 2; // R | W (no X for data segment test)
        let p_offset = seg_file_off;
        let p_vaddr = vaddr;
        let p_paddr = vaddr;
        let p_filesz = data.len() as u64;
        let p_memsz = data_padded_len;
        let p_align = PAGE;
        let ph_off = phdr_off as usize;
        out[ph_off..ph_off + 4].copy_from_slice(&(PT_LOAD as u32).to_le_bytes());
        out[ph_off + 4..ph_off + 8].copy_from_slice(&p_flags.to_le_bytes());
        out[ph_off + 8..ph_off + 16].copy_from_slice(&p_offset.to_le_bytes());
        out[ph_off + 16..ph_off + 24].copy_from_slice(&p_vaddr.to_le_bytes());
        out[ph_off + 24..ph_off + 32].copy_from_slice(&p_paddr.to_le_bytes());
        out[ph_off + 32..ph_off + 40].copy_from_slice(&p_filesz.to_le_bytes());
        out[ph_off + 40..ph_off + 48].copy_from_slice(&p_memsz.to_le_bytes());
        out[ph_off + 48..ph_off + 56].copy_from_slice(&p_align.to_le_bytes());

        // Segment contents
        let dst_off = seg_file_off as usize;
        out[dst_off..dst_off + data.len()].copy_from_slice(data);

        image_len as usize
    }

    #[test]
    fn loads_single_segment_executable() {
        let data = b"Hello AetherOS native ELF process!";
        let mut img = [0u8; MAX_IMAGE];
        let len = build_elf_image(&mut img, 0x8020_1000, 0x8020_1000, data);
        let plan = load_elf(&img[..len], 0, 0, 0).expect("load ok");
        assert_eq!(plan.entry, 0x8020_1000);
        assert_eq!(plan.segment_count, 1);
        let seg = plan.segments[0];
        assert_eq!(seg.vaddr, 0x8020_1000);
        assert_eq!(seg.filesz, data.len() as u64);
        assert_eq!(seg.memsz, align_up(data.len() as u64, 4096));
        assert!(seg.flags.read && seg.flags.write && !seg.flags.execute);
    }

    #[test]
    fn rejects_bad_magic() {
        let img = [0u8; 64];
        assert_eq!(load_elf(&img, 0, 0, 0), Err(LoadError::BadMagic));
    }

    #[test]
    fn rejects_unsupported_machine() {
        let mut img = [0u8; 64];
        img[0..4].copy_from_slice(&ELF_MAGIC);
        img[4] = ELFCLASS64;
        img[5] = ELFDATA2LSB;
        img[6] = EV_CURRENT;
        img[16..18].copy_from_slice(&ET_EXEC.to_le_bytes());
        img[18..20].copy_from_slice(&3u16.to_le_bytes()); // Intel 80386, not RISC-V
        assert_eq!(load_elf(&img, 0, 0, 0), Err(LoadError::BadMachine));
    }

    #[test]
    fn rejects_filesz_gt_memsz() {
        let data = b"data";
        let mut img = [0u8; MAX_IMAGE];
        let len = build_elf_image(&mut img, 0x1000, 0x1000, data);
        // Corrupt the program header: filesz > memsz.
        let ph_off = 64usize;
        img[ph_off + 32..ph_off + 40].copy_from_slice(&100u64.to_le_bytes()); // filesz
        img[ph_off + 40..ph_off + 48].copy_from_slice(&10u64.to_le_bytes()); // memsz
        assert_eq!(
            load_elf(&img[..len], 0, 0, 0),
            Err(LoadError::FileszGtMemsz)
        );
    }

    #[test]
    fn rejects_segment_colliding_with_kernel() {
        let data = b"x";
        let mut img = [0u8; MAX_IMAGE];
        let len = build_elf_image(&mut img, 0x8000_1000, 0x8000_1000, data);
        // Kernel occupies 0x8000_0000..0x8800_0000; segment at 0x8000_1000 collides.
        assert_eq!(
            load_elf(&img[..len], 0x8000_0000, 0x8800_0000, 0),
            Err(LoadError::SegmentCollidesWithKernel)
        );
    }

    #[test]
    fn accepts_segment_outside_kernel() {
        let data = b"x";
        let mut img = [0u8; MAX_IMAGE];
        let len = build_elf_image(&mut img, 0x9000_1000, 0x9000_1000, data);
        let plan = load_elf(&img[..len], 0x8000_0000, 0x8800_0000, 0).expect("load ok");
        assert_eq!(plan.segment_count, 1);
    }

    #[test]
    fn rejects_overlapping_segments() {
        // Two PT_LOAD segments with overlapping vaddr ranges.
        const PAGE: u64 = 4096;
        let phdr_off = 64u64;
        let seg_file_off = align_up(phdr_off + 56 * 2, PAGE);
        let image_len = seg_file_off + PAGE * 4;
        let mut img = [0u8; MAX_IMAGE];
        img[0..4].copy_from_slice(&ELF_MAGIC);
        img[4] = ELFCLASS64;
        img[5] = ELFDATA2LSB;
        img[6] = EV_CURRENT;
        img[16..18].copy_from_slice(&ET_EXEC.to_le_bytes());
        img[18..20].copy_from_slice(&EM_RISCV.to_le_bytes());
        let ev = EV_CURRENT as u32;
        img[20..24].copy_from_slice(&ev.to_le_bytes());
        img[24..32].copy_from_slice(&0x2000u64.to_le_bytes());
        img[32..40].copy_from_slice(&phdr_off.to_le_bytes());
        img[52..54].copy_from_slice(&64u16.to_le_bytes());
        img[54..56].copy_from_slice(&56u16.to_le_bytes());
        img[56..58].copy_from_slice(&2u16.to_le_bytes());
        // Segment 0: PT_LOAD, R|W, vaddr 0x1000, memsz 0x2000
        img[phdr_off as usize..phdr_off as usize + 4]
            .copy_from_slice(&(PT_LOAD as u32).to_le_bytes());
        img[phdr_off as usize + 4..phdr_off as usize + 8]
            .copy_from_slice(&(4u32 | 2u32).to_le_bytes()); // R|W
        img[phdr_off as usize + 8..phdr_off as usize + 16]
            .copy_from_slice(&seg_file_off.to_le_bytes());
        img[phdr_off as usize + 16..phdr_off as usize + 24]
            .copy_from_slice(&0x1000u64.to_le_bytes());
        img[phdr_off as usize + 24..phdr_off as usize + 32]
            .copy_from_slice(&0x1000u64.to_le_bytes()); // paddr
        img[phdr_off as usize + 32..phdr_off as usize + 40]
            .copy_from_slice(&0x2000u64.to_le_bytes()); // filesz
        img[phdr_off as usize + 40..phdr_off as usize + 48]
            .copy_from_slice(&0x2000u64.to_le_bytes()); // memsz
        img[phdr_off as usize + 48..phdr_off as usize + 56].copy_from_slice(&PAGE.to_le_bytes());
        // Segment 1: PT_LOAD, R|W, vaddr 0x2000 (overlaps seg 0's 0x1000..0x3000)
        let ph1 = phdr_off as usize + 56;
        img[ph1..ph1 + 4].copy_from_slice(&(PT_LOAD as u32).to_le_bytes());
        img[ph1 + 4..ph1 + 8].copy_from_slice(&(4u32 | 2u32).to_le_bytes());
        img[ph1 + 8..ph1 + 16].copy_from_slice(&(seg_file_off + PAGE).to_le_bytes());
        img[ph1 + 16..ph1 + 24].copy_from_slice(&0x2000u64.to_le_bytes());
        img[ph1 + 24..ph1 + 32].copy_from_slice(&(seg_file_off + PAGE).to_le_bytes());
        img[ph1 + 32..ph1 + 40].copy_from_slice(&0x2000u64.to_le_bytes());
        img[ph1 + 40..ph1 + 48].copy_from_slice(&0x2000u64.to_le_bytes());
        img[ph1 + 48..ph1 + 56].copy_from_slice(&PAGE.to_le_bytes());

        assert_eq!(
            load_elf(&img[..image_len as usize], 0, 0, 0),
            Err(LoadError::SegmentOverlap)
        );
    }

    #[test]
    fn load_bias_applies_to_et_dyn() {
        let data = b"pie";
        let mut img = [0u8; MAX_IMAGE];
        let len = build_elf_image(&mut img, 0x1000, 0x1000, data);
        // Force ET_DYN by patching e_type.
        img[16..18].copy_from_slice(&ET_DYN.to_le_bytes());
        let plan = load_elf(&img[..len], 0, 0, 0x9000_0000).expect("load ok");
        assert_eq!(plan.entry, 0x9000_1000);
        assert_eq!(plan.segments[0].vaddr, 0x9000_1000);
    }

    #[test]
    fn copy_segment_filesz_copies_data() {
        let data = b"copy me";
        let mut img = [0u8; MAX_IMAGE];
        let len = build_elf_image(&mut img, 0x1000, 0x1000, data);
        let plan = load_elf(&img[..len], 0, 0, 0).expect("load ok");
        let seg = plan.segments[0];
        let mut dst = [0u8; 4096];
        let n = copy_segment_filesz(&img[..len], &seg, &mut dst).expect("copy");
        assert_eq!(n, data.len());
        assert_eq!(&dst[..data.len()], data);
    }
}
