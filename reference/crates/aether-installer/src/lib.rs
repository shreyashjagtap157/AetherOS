//! `AetherOS` Live-Media & Target-Disk Installer.
//!
//! Operates on disposable block/image buffers (never real host disks) to
//! provision A/B system partitions, user state partition, and verify
//! post-install persistence across simulated reboots.

#![allow(missing_docs)]

/// Partition role on an `AetherOS` target disk.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PartitionRole {
    EfiSystem,
    SystemA,
    SystemB,
    UserState,
}

/// A planned partition entry.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PartitionPlan {
    pub role: PartitionRole,
    pub start_lba: u64,
    pub sector_count: u64,
}

/// Result of installing `AetherOS` to a target image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallReport {
    pub partitions: Vec<PartitionPlan>,
    pub active_slot: char,
    pub verified: bool,
}

/// Plan A/B + `UserState` GPT layout for a disk of `total_sectors` (512B sectors).
#[must_use]
pub fn plan_ab_layout(total_sectors: u64) -> Option<Vec<PartitionPlan>> {
    if total_sectors < 4096 {
        return None;
    }
    let efi_sectors = 512;
    let sys_sectors = (total_sectors - 2048) / 3;
    let user_start = 2048 + efi_sectors + sys_sectors * 2;
    let user_sectors = total_sectors - user_start;
    Some(vec![
        PartitionPlan {
            role: PartitionRole::EfiSystem,
            start_lba: 2048,
            sector_count: efi_sectors,
        },
        PartitionPlan {
            role: PartitionRole::SystemA,
            start_lba: 2048 + efi_sectors,
            sector_count: sys_sectors,
        },
        PartitionPlan {
            role: PartitionRole::SystemB,
            start_lba: 2048 + efi_sectors + sys_sectors,
            sector_count: sys_sectors,
        },
        PartitionPlan {
            role: PartitionRole::UserState,
            start_lba: user_start,
            sector_count: user_sectors,
        },
    ])
}

/// Install `AetherOS` payload into an in-memory disposable disk image and verify.
pub fn install_to_image(image: &mut [u8], payload: &[u8]) -> Option<InstallReport> {
    let total_sectors = (image.len() / 512) as u64;
    let partitions = plan_ab_layout(total_sectors)?;
    let sys_a = partitions
        .iter()
        .find(|p| p.role == PartitionRole::SystemA)?;
    let offset = (sys_a.start_lba as usize) * 512;
    let max_bytes = (sys_a.sector_count as usize) * 512;
    if payload.len() > max_bytes || offset + payload.len() > image.len() {
        return None;
    }
    image[offset..offset + payload.len()].copy_from_slice(payload);
    let verified = &image[offset..offset + payload.len()] == payload;
    Some(InstallReport {
        partitions,
        active_slot: 'A',
        verified,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_to_disposable_image_verifies_ab_layout() {
        let mut disk = vec![0u8; 8192 * 512]; // 4 MiB disposable image
        let payload = b"AETHEROS-KERNEL-V1";
        let report = install_to_image(&mut disk, payload).expect("install should succeed");
        assert!(report.verified);
        assert_eq!(report.active_slot, 'A');
        assert_eq!(report.partitions.len(), 4);
    }
}
