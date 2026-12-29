//! `AetherOS` `#![no_std]` VirtIO-GPU (2D) & VirtIO-Input Driver Protocols.
//!
//! Implements OASIS `VirtIO` 1.2 controlq structures for 2D framebuffer
//! scanout and `virtio_input_event` decoding for keyboard/pointer/touch.

#![no_std]
#![allow(missing_docs)]

/// VirtIO-GPU controlq command types (`VirtIO` 1.2 Section 5.7.6.7).
#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum GpuCmdType {
    GetDisplayInfo = 0x0100,
    ResourceCreate2d = 0x0101,
    ResourceUnref = 0x0102,
    SetScanout = 0x0103,
    ResourceFlush = 0x0104,
    TransferToHost2d = 0x0105,
    ResourceAttachBacking = 0x0106,
    ResourceDetachBacking = 0x0107,
}

/// VirtIO-GPU pixel formats.
#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum GpuFormat {
    B8G8R8A8Unorm = 1,
    R8G8B8A8Unorm = 67,
}

/// VirtIO-GPU control header (24 bytes).
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GpuCtrlHdr {
    pub cmd_type: u32,
    pub flags: u32,
    pub fence_id: u64,
    pub ctx_id: u32,
    pub padding: u32,
}

impl GpuCtrlHdr {
    #[must_use]
    pub const fn new(cmd_type: GpuCmdType) -> Self {
        Self {
            cmd_type: cmd_type as u32,
            flags: 0,
            fence_id: 0,
            ctx_id: 0,
            padding: 0,
        }
    }
}

/// VirtIO-GPU 2D rectangle.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GpuRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// `VIRTIO_GPU_CMD_RESOURCE_CREATE_2D` payload.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GpuResourceCreate2d {
    pub hdr: GpuCtrlHdr,
    pub resource_id: u32,
    pub format: u32,
    pub width: u32,
    pub height: u32,
}

/// `VIRTIO_GPU_CMD_SET_SCANOUT` payload.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GpuSetScanout {
    pub hdr: GpuCtrlHdr,
    pub r: GpuRect,
    pub scanout_id: u32,
    pub resource_id: u32,
}

/// `VIRTIO_GPU_CMD_TRANSFER_TO_HOST_2D` payload.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GpuTransferToHost2d {
    pub hdr: GpuCtrlHdr,
    pub r: GpuRect,
    pub offset: u64,
    pub resource_id: u32,
    pub padding: u32,
}

/// `VIRTIO_GPU_CMD_RESOURCE_FLUSH` payload.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GpuResourceFlush {
    pub hdr: GpuCtrlHdr,
    pub r: GpuRect,
    pub resource_id: u32,
    pub padding: u32,
}

/// VirtIO-Input event (8 bytes, matches Linux `input_event` type/code/value).
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct VirtioInputEvent {
    pub event_type: u16,
    pub code: u16,
    pub value: u32,
}

pub const EV_SYN: u16 = 0x00;
pub const EV_KEY: u16 = 0x01;
pub const EV_REL: u16 = 0x02;
pub const EV_ABS: u16 = 0x03;

/// VirtIO-Sound controlq request types (`VirtIO` 1.2 Section 5.14.6).
#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SndCmdType {
    PcmSetParams = 0x0101,
    PcmPrepare = 0x0102,
    PcmStart = 0x0104,
    PcmStop = 0x0105,
}

/// VirtIO-Sound PCM stream parameters.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SndPcmSetParams {
    pub code: u32,
    pub stream_id: u32,
    pub buffer_bytes: u32,
    pub period_bytes: u32,
    pub features: u32,
    pub channels: u8,
    pub format: u8,
    pub rate: u8,
    pub padding: u8,
}

/// VirtIO-Sound PCM transfer header (txq/rxq).
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SndPcmXfer {
    pub stream_id: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::size_of;

    #[test]
    fn virtio_gpu_and_input_struct_sizes_match_spec() {
        assert_eq!(size_of::<GpuCtrlHdr>(), 24);
        assert_eq!(size_of::<GpuResourceCreate2d>(), 40);
        assert_eq!(size_of::<GpuSetScanout>(), 48);
        assert_eq!(size_of::<GpuTransferToHost2d>(), 56);
        assert_eq!(size_of::<GpuResourceFlush>(), 48);
        assert_eq!(size_of::<VirtioInputEvent>(), 8);
        assert_eq!(size_of::<SndPcmSetParams>(), 24);
        assert_eq!(size_of::<SndPcmXfer>(), 4);
    }

    #[test]
    fn gpu_cmd_headers_encode_command_type() {
        let cmd = GpuResourceCreate2d {
            hdr: GpuCtrlHdr::new(GpuCmdType::ResourceCreate2d),
            resource_id: 1,
            format: GpuFormat::R8G8B8A8Unorm as u32,
            width: 1280,
            height: 720,
        };
        assert_eq!(cmd.hdr.cmd_type, 0x0101);
        assert_eq!(cmd.width, 1280);
    }
}
