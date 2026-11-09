#![no_main]
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use uefi::boot::{self, ScopedProtocol};
use uefi::fs::FileSystem;
use uefi::prelude::*;
use uefi::proto::media::fs::SimpleFileSystem;
use uefi::runtime::{self, ResetType, VariableAttributes, VariableVendor};
use uefi::{CStr16, CString16, Guid};

const VARS: &[(Guid, &str, usize)] = &[
    (Guid::from_bytes([0x43, 0xD6, 0x87, 0xEC, 0xA4, 0xEB, 0xB5, 0x4B, 0xA1, 0xE5, 0x3F, 0x3E, 0x36, 0xB2, 0x0D, 0xA9]), "Setup", 2722),
    (Guid::from_bytes([0x61, 0xDF, 0xE4, 0x8B, 0xCA, 0x93, 0xD2, 0x11, 0xAA, 0x0D, 0x00, 0xE0, 0x98, 0x03, 0x2B, 0x8C]), "PlatformLang", 6),
    (Guid::from_bytes([0x61, 0xDF, 0xE4, 0x8B, 0xCA, 0x93, 0xD2, 0x11, 0xAA, 0x0D, 0x00, 0xE0, 0x98, 0x03, 0x2B, 0x8C]), "Timeout", 2),
    (Guid::from_bytes([0x38, 0xFA, 0x11, 0xC8, 0xC8, 0x42, 0x79, 0x45, 0xA9, 0xBB, 0x60, 0xE9, 0x4E, 0xDD, 0xFB, 0x34]), "AMITSESetup", 65),
    (Guid::from_bytes([0xFF, 0x97, 0x8F, 0xB0, 0xE8, 0xE6, 0x93, 0x41, 0xA9, 0x97, 0x5E, 0x9E, 0x9B, 0x0A, 0xDB, 0x32]), "CpuSetup", 585),
    (Guid::from_bytes([0x8C, 0xE2, 0xC5, 0x72, 0x83, 0x77, 0xA1, 0x43, 0x87, 0x67, 0xFA, 0xD7, 0x3F, 0xCC, 0xAF, 0xA4]), "SaSetup", 1088),
    (Guid::from_bytes([0xF1, 0xB7, 0x70, 0x45, 0xE8, 0xAD, 0x43, 0x49, 0x8D, 0xC3, 0x40, 0x64, 0x72, 0x84, 0x23, 0x84]), "PchSetup", 1736),
    (Guid::from_bytes([0x2D, 0x12, 0x32, 0x54, 0x34, 0xD0, 0xD2, 0x49, 0xA6, 0xDE, 0x65, 0xA8, 0x29, 0xEB, 0x4C, 0x74]), "MeSetup", 53),
    (Guid::from_bytes([0x2D, 0x12, 0x32, 0x54, 0x34, 0xD0, 0xD2, 0x49, 0xA6, 0xDE, 0x65, 0xA8, 0x29, 0xEB, 0x4C, 0x74]), "MeSetupStorage", 17),
    (Guid::from_bytes([0xCA, 0x2D, 0x19, 0x64, 0x34, 0xD0, 0xD2, 0x49, 0xA6, 0xDE, 0x65, 0xA8, 0x29, 0xEB, 0x4C, 0x74]), "IccAdvancedSetupDataVar", 8),
    (Guid::from_bytes([0x19, 0xE7, 0xF8, 0xAA, 0xF8, 0x48, 0x99, 0x40, 0xA6, 0xF7, 0x64, 0x5F, 0xBD, 0x69, 0x4C, 0x3D]), "SiSetup", 7),
    (Guid::from_bytes([0x74, 0x5E, 0x0A, 0xDE, 0x3E, 0x4E, 0x96, 0x3D, 0xA4, 0x40, 0x2C, 0x96, 0xEC, 0xBD, 0x3C, 0x97]), "DebugConfigData", 17),
    (Guid::from_bytes([0xA3, 0x31, 0x1C, 0xC6, 0x5D, 0xCB, 0xDD, 0x46, 0x9F, 0xE5, 0x8A, 0x82, 0xBB, 0xC7, 0x24, 0x83]), "AmiWrapperSetup", 5),
    (Guid::from_bytes([0xBC, 0xC1, 0x0C, 0x6B, 0x0F, 0x91, 0x1E, 0x41, 0xB6, 0xCB, 0x0E, 0x31, 0x4D, 0x0B, 0xB8, 0xC1]), "SioSetupData", 1),
    (Guid::from_bytes([0x43, 0xD6, 0x87, 0xEC, 0xA4, 0xEB, 0xB5, 0x4B, 0xA1, 0xE5, 0x3F, 0x3E, 0x36, 0xB2, 0x0D, 0xA9]), "UsbSupport", 49),
    (Guid::from_bytes([0x16, 0x5D, 0x40, 0xD1, 0xFC, 0x7A, 0x95, 0x46, 0xBB, 0x12, 0x41, 0x45, 0x9D, 0x36, 0x95, 0xA2]), "NetworkStackVar", 8),
    (Guid::from_bytes([0x43, 0xD6, 0x87, 0xEC, 0xA4, 0xEB, 0xB5, 0x4B, 0xA1, 0xE5, 0x3F, 0x3E, 0x36, 0xB2, 0x0D, 0xA9]), "SdioDevConfiguration", 82),
    (Guid::from_bytes([0x4A, 0x10, 0x59, 0x7B, 0x0D, 0xC0, 0x58, 0x41, 0x87, 0xFF, 0xF0, 0x4D, 0x63, 0x96, 0xA9, 0x15]), "SecureBootSetup", 7),
    (Guid::from_bytes([0x43, 0xD6, 0x87, 0xEC, 0xA4, 0xEB, 0xB5, 0x4B, 0xA1, 0xE5, 0x3F, 0x3E, 0x36, 0xB2, 0x0D, 0xA9]), "ALCSetup", 256),
    (Guid::from_bytes([0xBE, 0xC6, 0xCD, 0x97, 0x92, 0x77, 0x82, 0x47, 0xBA, 0x6D, 0xE6, 0xE3, 0xBB, 0x56, 0xAC, 0xD8]), "ROM_CMN", 312),
    (Guid::from_bytes([0x04, 0xF3, 0xA9, 0xAC, 0xE2, 0x21, 0x52, 0x48, 0x98, 0x75, 0x7F, 0xF4, 0x88, 0x1D, 0x67, 0xA5]), "PCI_COMMON", 8),
];

fn lookup(guid: &Guid, name: &str) -> Option<usize> {
    VARS.iter()
        .find(|(g, n, _)| g == guid && *n == name)
        .map(|(_, _, size)| *size)
}

fn reset_now() -> ! {
    runtime::reset(ResetType::COLD, Status::SUCCESS, None)
}

#[entry]
fn main() -> Status {
    let _ = uefi::helpers::init();

    let fs: ScopedProtocol<SimpleFileSystem> =
        match boot::get_image_file_system(boot::image_handle()) {
            Ok(fs) => fs,
            Err(_) => return Status::DEVICE_ERROR,
        };
    let mut fs = FileSystem::new(fs);

    let dir = CString16::try_from("\\EFI\\hp-nvram").unwrap();
    let _ = fs.create_dir_all(&*dir);
    let patch_path = CString16::try_from("\\EFI\\hp-nvram\\patch.bin").unwrap();
    let log_path = CString16::try_from("\\EFI\\hp-nvram\\result.txt").unwrap();

    let patch = match fs.read(&*patch_path) {
        Ok(data) => data,
        Err(_) => {
            let _ = fs.write(&*log_path, b"HPNV: no patch.bin found\n");
            reset_now();
        }
    };

    let mut log = String::new();
    if patch.len() < 8 || &patch[0..4] != b"HPNV" {
        log.push_str("HPNV: bad header\n");
        let _ = fs.write(&*log_path, log.as_bytes());
        reset_now();
    }
    let count = u16::from_le_bytes([patch[6], patch[7]]) as usize;
    let mut pos = 8usize;
    let mut applied = 0usize;

    for _ in 0..count {
        if pos + 22 > patch.len() {
            log.push_str("ERR: truncated entry header\n");
            break;
        }
        let mut guid_bytes = [0u8; 16];
        guid_bytes.copy_from_slice(&patch[pos..pos + 16]);
        pos += 16;
        let attrs_bits = u32::from_le_bytes([
            patch[pos],
            patch[pos + 1],
            patch[pos + 2],
            patch[pos + 3],
        ]);
        pos += 4;
        let name_len = u16::from_le_bytes([patch[pos], patch[pos + 1]]) as usize;
        pos += 2;
        if pos + name_len + 4 > patch.len() || name_len < 2 || name_len % 2 != 0 {
            log.push_str("ERR: truncated entry name\n");
            break;
        }
        let name_bytes = &patch[pos..pos + name_len];
        pos += name_len;
        let data_len = u32::from_le_bytes([
            patch[pos],
            patch[pos + 1],
            patch[pos + 2],
            patch[pos + 3],
        ]) as usize;
        pos += 4;
        if pos + data_len > patch.len() {
            log.push_str("ERR: truncated entry data\n");
            break;
        }
        let data = &patch[pos..pos + data_len];
        pos += data_len;

        let units: Vec<u16> = name_bytes
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let name = match CStr16::from_u16_with_nul(&units) {
            Ok(n) => n.to_string(),
            Err(_) => {
                log.push_str("ERR: bad UTF-16 name\n");
                continue;
            }
        };
        let guid = Guid::from_bytes(guid_bytes);
        let Some(expected_len) = lookup(&guid, &name) else {
            log.push_str(&format!("ERR: {} not in whitelist\n", name));
            continue;
        };
        if data_len != expected_len {
            log.push_str(&format!(
                "ERR: {} size {} != {}\n",
                name, data_len, expected_len
            ));
            continue;
        }
        let name_cstr = match CStr16::from_u16_with_nul(&units) {
            Ok(n) => n,
            Err(_) => continue,
        };
        let attrs = VariableAttributes::from_bits_retain(attrs_bits);
        match runtime::set_variable(name_cstr, &VariableVendor(guid), attrs, data) {
            Ok(()) => {
                applied += 1;
                log.push_str(&format!("OK {}\n", name));
            }
            Err(e) => {
                log.push_str(&format!("ERR {}: {:?}\n", name, e));
            }
        }
    }

    log.push_str(&format!("HPNV: {} variable(s) applied\n", applied));
    let _ = fs.write(&*log_path, log.as_bytes());
    let _ = fs.remove_file(&*patch_path);
    reset_now();
}
