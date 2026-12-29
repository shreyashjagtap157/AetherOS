//! RISC-V Sv39 (3-level, 39-bit virtual address) Memory Management Unit.
//!
//! Provides capability-aligned page-table construction, 4 KiB page and 2 MiB
//! megapage mapping/unmapping, software address translation, and `satp`
//! construction.

#![no_std]
#![allow(static_mut_refs)]
#![allow(unsafe_op_in_unsafe_fn)]

/// Page size in bytes (4 KiB).
pub const PAGE_SIZE: usize = 4096;

/// Sv39 mode value in `satp[63:60]`.
pub const SATP_MODE_SV39: u64 = 8;

/// Page Table Entry flags per RISC-V Privileged Specification v1.12.
pub mod pte_flags {
    /// Valid bit.
    pub const V: u64 = 1 << 0;
    /// Readable bit.
    pub const R: u64 = 1 << 1;
    /// Writable bit.
    pub const W: u64 = 1 << 2;
    /// Executable bit.
    pub const X: u64 = 1 << 3;
    /// User-mode accessible bit.
    pub const U: u64 = 1 << 4;
    /// Global mapping bit.
    pub const G: u64 = 1 << 5;
    /// Accessed bit.
    pub const A: u64 = 1 << 6;
    /// Dirty bit.
    pub const D: u64 = 1 << 7;
}

/// A single 64-bit Sv39 Page Table Entry.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PageTableEntry(pub u64);

impl PageTableEntry {
    /// Returns an empty (invalid) PTE.
    #[must_use]
    pub const fn empty() -> Self {
        Self(0)
    }

    /// Returns `true` if the `V` bit is set.
    #[must_use]
    pub const fn is_valid(self) -> bool {
        (self.0 & pte_flags::V) != 0
    }

    /// Returns `true` if any of `R`, `W`, or `X` is set (leaf PTE).
    #[must_use]
    pub const fn is_leaf(self) -> bool {
        (self.0 & (pte_flags::R | pte_flags::W | pte_flags::X)) != 0
    }

    /// Returns the 44-bit Physical Page Number.
    #[must_use]
    pub const fn ppn(self) -> u64 {
        (self.0 >> 10) & 0x0FFF_FFFF_FFFF
    }

    /// Returns the physical address encoded by this PTE's PPN.
    #[must_use]
    pub const fn paddr(self) -> u64 {
        self.ppn() << 12
    }

    /// Constructs a PTE from a physical address and flag bits.
    #[must_use]
    pub const fn from_paddr(paddr: u64, flags: u64) -> Self {
        let ppn = (paddr >> 12) & 0x0FFF_FFFF_FFFF;
        Self((ppn << 10) | flags)
    }
}

/// A 4 KiB-aligned Sv39 page table (512 entries * 8 bytes = 4096 bytes).
#[repr(C, align(4096))]
pub struct PageTable {
    /// The 512 page-table entries.
    pub entries: [PageTableEntry; 512],
}

impl PageTable {
    /// Creates a zeroed `PageTable`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: [PageTableEntry::empty(); 512],
        }
    }

    /// Clears all 512 entries to empty.
    pub fn clear(&mut self) {
        for e in &mut self.entries {
            *e = PageTableEntry::empty();
        }
    }
}

impl Default for PageTable {
    fn default() -> Self {
        Self::new()
    }
}

/// Static pool of page-table frames for `#![no_std]` early kernel & ASID spaces.
const MAX_PT_FRAMES: usize = 64;

#[repr(C, align(4096))]
struct PtPool {
    frames: [PageTable; MAX_PT_FRAMES],
    next: usize,
}

static mut PT_POOL: PtPool = PtPool {
    frames: [const { PageTable::new() }; MAX_PT_FRAMES],
    next: 0,
};

/// Allocate a zeroed 4 KiB-aligned `PageTable` from the static kernel pool.
///
/// # Safety
/// Must be called in a single-threaded or externally synchronized context.
pub unsafe fn alloc_page_table() -> Option<*mut PageTable> {
    if PT_POOL.next >= MAX_PT_FRAMES {
        return None;
    }
    let idx = PT_POOL.next;
    PT_POOL.next += 1;
    let ptr = &raw mut PT_POOL.frames[idx];
    (*ptr).clear();
    Some(ptr)
}

/// Extract Sv39 `VPN[level]` (level 2 = bits 38:30, level 1 = bits 29:21, level 0 = bits 20:12).
#[inline]
const fn vpn(vaddr: u64, level: usize) -> usize {
    ((vaddr >> (12 + 9 * level)) & 0x1FF) as usize
}

/// Map a single 4 KiB page `vaddr -> paddr` with `flags` (automatically sets `V | A | D`).
///
/// # Safety
/// `root` must point to a valid, 4 KiB-aligned `PageTable`.
pub unsafe fn map_page(root: *mut PageTable, vaddr: u64, paddr: u64, flags: u64) -> bool {
    let mut table = root;
    for level in (1..=2).rev() {
        let idx = vpn(vaddr, level);
        let entry = (*table).entries[idx];
        if entry.is_valid() {
            if entry.is_leaf() {
                return false;
            }
            table = entry.paddr() as *mut PageTable;
        } else {
            let Some(next_pt) = alloc_page_table() else {
                return false;
            };
            (*table).entries[idx] = PageTableEntry::from_paddr(next_pt as u64, pte_flags::V);
            table = next_pt;
        }
    }
    let idx0 = vpn(vaddr, 0);
    (*table).entries[idx0] =
        PageTableEntry::from_paddr(paddr, flags | pte_flags::V | pte_flags::A | pte_flags::D);
    true
}

/// Map a 2 MiB megapage (`level == 1` leaf) `vaddr -> paddr` with `flags`.
///
/// # Safety
/// `root` must point to a valid, 4 KiB-aligned `PageTable`.
pub unsafe fn map_megapage(root: *mut PageTable, vaddr: u64, paddr: u64, flags: u64) -> bool {
    let idx2 = vpn(vaddr, 2);
    let entry2 = (*root).entries[idx2];
    let table1 = if !entry2.is_valid() {
        let Some(next_pt) = alloc_page_table() else {
            return false;
        };
        (*root).entries[idx2] = PageTableEntry::from_paddr(next_pt as u64, pte_flags::V);
        next_pt
    } else if entry2.is_leaf() {
        return false;
    } else {
        entry2.paddr() as *mut PageTable
    };
    let idx1 = vpn(vaddr, 1);
    (*table1).entries[idx1] =
        PageTableEntry::from_paddr(paddr, flags | pte_flags::V | pte_flags::A | pte_flags::D);
    true
}

/// Unmap a single 4 KiB page at `vaddr`. Returns `true` if a valid leaf was cleared.
///
/// # Safety
/// `root` must point to a valid, 4 KiB-aligned `PageTable`.
pub unsafe fn unmap_page(root: *mut PageTable, vaddr: u64) -> bool {
    let mut table = root;
    for level in (1..=2).rev() {
        let idx = vpn(vaddr, level);
        let entry = (*table).entries[idx];
        if !entry.is_valid() || entry.is_leaf() {
            return false;
        }
        table = entry.paddr() as *mut PageTable;
    }
    let idx0 = vpn(vaddr, 0);
    if (*table).entries[idx0].is_valid() {
        (*table).entries[idx0] = PageTableEntry::empty();
        true
    } else {
        false
    }
}

/// Software Sv39 walk: returns `Some((paddr, flags))` if `vaddr` is mapped.
///
/// # Safety
/// `root` must point to a valid, 4 KiB-aligned `PageTable`.
#[must_use]
pub unsafe fn translate(root: *const PageTable, vaddr: u64) -> Option<(u64, u64)> {
    let mut table = root;
    for level in (0..=2).rev() {
        let idx = vpn(vaddr, level);
        let entry = (*table).entries[idx];
        if !entry.is_valid() {
            return None;
        }
        if entry.is_leaf() {
            let offset_mask = (1u64 << (12 + 9 * level)) - 1;
            let paddr = (entry.paddr() & !offset_mask) | (vaddr & offset_mask);
            return Some((paddr, entry.0 & 0x3FF));
        }
        table = entry.paddr() as *const PageTable;
    }
    None
}

/// Construct an Sv39 `satp` value from `asid` (16-bit) and `root` page-table physical address.
#[inline]
#[must_use]
pub fn make_satp(asid: u16, root: *const PageTable) -> u64 {
    let ppn = (root as u64) >> 12;
    (SATP_MODE_SV39 << 60) | (u64::from(asid) << 44) | (ppn & 0x0FFF_FFFF_FFFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_translate_and_unmap_4k_page() {
        unsafe {
            let root = alloc_page_table().unwrap();
            let vaddr = 0x0000_0000_4000_1234u64;
            let paddr = 0x0000_0000_8050_0000u64;
            assert!(map_page(
                root,
                vaddr & !0xFFF,
                paddr,
                pte_flags::R | pte_flags::U
            ));
            let (resolved, flags) = translate(root, vaddr).expect("page should translate");
            assert_eq!(resolved, paddr + 0x234);
            assert_ne!(flags & pte_flags::R, 0);
            assert_ne!(flags & pte_flags::U, 0);
            assert_eq!(flags & pte_flags::W, 0);
            assert!(unmap_page(root, vaddr & !0xFFF));
            assert_eq!(translate(root, vaddr), None);
        }
    }

    #[test]
    fn map_and_translate_2m_megapage() {
        unsafe {
            let root = alloc_page_table().unwrap();
            let base = 0x8020_0000u64;
            assert!(map_megapage(
                root,
                base,
                base,
                pte_flags::R | pte_flags::W | pte_flags::X
            ));
            let (resolved, flags) =
                translate(root, base + 0x12_3456).expect("megapage should translate");
            assert_eq!(resolved, base + 0x12_3456);
            assert_ne!(flags & pte_flags::X, 0);
        }
    }

    #[test]
    fn make_satp_encodes_mode_and_asid() {
        let pt = PageTable::new();
        let satp = make_satp(42, &raw const pt);
        assert_eq!(satp >> 60, SATP_MODE_SV39);
        assert_eq!((satp >> 44) & 0xFFFF, 42);
    }
}
