//! Edición offline del store NVAR dentro de la imagen 08819.bin.
use anyhow::{Context, Result, bail};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::model::{Change, VarMeta};

pub const IMAGE_SIZE: usize = 16 * 1024 * 1024;
pub const NVAR_FILE_OFFSET: usize = 0x803078;
pub const NVAR_DATA_OFFSET: usize = 0x803090;

// CEF5B9A3-476D-497F-9FDC-E98143E0422C, en formato de bytes de EFI.
const NVAR_FILE_GUID: [u8; 16] = [
    0xA3, 0xB9, 0xF5, 0xCE, 0x6D, 0x47, 0x7F, 0x49, 0x9F, 0xDC, 0xE9, 0x81, 0x43, 0xE0, 0x42,
    0x2C,
];

#[derive(Debug, Clone)]
pub struct Slot {
    pub offset: usize,
    pub size: usize,
}

#[derive(Debug)]
pub struct BiosImage {
    pub path: PathBuf,
    pub bytes: Vec<u8>,
    pub slots: HashMap<String, Slot>,
}

fn name_of(data: &[u8], start: usize, end: usize) -> Option<String> {
    let mut out = Vec::new();
    for &b in &data[start..end] {
        if b == 0 {
            break;
        }
        if !(0x20..=0x7E).contains(&b) {
            return None;
        }
        out.push(b);
    }
    if out.is_empty() {
        None
    } else {
        Some(String::from_utf8_lossy(&out).to_string())
    }
}

/// Ruta de la imagen original: `HP_NVRAM_IMAGE` o la primera ubicación conocida.
pub fn default_image_path() -> PathBuf {
    if let Some(path) = std::env::var_os("HP_NVRAM_IMAGE") {
        return PathBuf::from(path);
    }
    let documents = std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Documents"))
        .unwrap_or_else(|| PathBuf::from("/home/tsu/Documents"));
    let candidates = [
        documents.join("HP/08819.bin"),
        documents.join("hp bios/08819.bin"),
        PathBuf::from("08819.bin"),
    ];
    candidates
        .iter()
        .find(|p| p.exists())
        .unwrap_or(&candidates[0])
        .clone()
}

impl BiosImage {
    pub fn open(path: impl AsRef<Path>, expected: &[VarMeta]) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let bytes = fs::read(&path)
            .with_context(|| format!("no se pudo abrir la imagen {}", path.display()))?;
        if bytes.len() != IMAGE_SIZE {
            bail!(
                "{}: tamaño {} bytes; se esperaban {} (16 MiB)",
                path.display(),
                bytes.len(),
                IMAGE_SIZE
            );
        }
        if bytes[NVAR_FILE_OFFSET..NVAR_FILE_OFFSET + 16] != NVAR_FILE_GUID {
            bail!("el GUID del archivo NVAR no coincide; ¿es una imagen 08819 válida?");
        }
        if !bytes.windows(9).any(|w| w == b"$BID08819") {
            bail!("no se encontró el ID de BIOS $BID08819 en la imagen");
        }

        // Primera entrada: StdDefaults. Su cuerpo contiene el store real.
        let top = NVAR_DATA_OFFSET;
        if &bytes[top..top + 4] != b"NVAR" {
            bail!("no se encontró la entrada StdDefaults");
        }
        let top_size = u16::from_le_bytes([bytes[top + 4], bytes[top + 5]]) as usize;
        let top_name_len = bytes[top + 11..top + top_size]
            .iter()
            .position(|b| *b == 0)
            .context("nombre StdDefaults inválido")?;
        let top_header = 11 + top_name_len + 1;
        let nested = top + top_header;
        let nested_end = top + top_size;

        let mut slots = HashMap::new();
        let mut pos = nested;
        while pos + 4 <= nested_end && &bytes[pos..pos + 4] == b"NVAR" {
            let full_size = u16::from_le_bytes([bytes[pos + 4], bytes[pos + 5]]) as usize;
            if full_size < 12 || pos + full_size > nested_end {
                bail!("entrada NVAR inválida en 0x{:X}", pos);
            }
            let name_rel = bytes[pos + 11..pos + full_size]
                .iter()
                .position(|b| *b == 0)
                .context("nombre NVAR inválido")?;
            let header_size = 11 + name_rel + 1;
            let name = name_of(&bytes, pos + 11, pos + full_size)
                .context("nombre NVAR no ASCII")?;
            let body_size = full_size - header_size;
            slots.insert(
                name.clone(),
                Slot {
                    offset: pos + header_size,
                    size: body_size,
                },
            );
            pos += full_size;
        }

        if slots.is_empty() {
            bail!("no se encontraron variables NVAR en la imagen");
        }

        // Validar tamaños contra el catálogo.
        for meta in expected {
            let Some(slot) = slots.get(&meta.name) else {
                bail!("la imagen no contiene la variable {}", meta.name);
            };
            if slot.size != meta.size {
                bail!(
                    "{}: tamaño en imagen 0x{:X}, esperado 0x{:X}",
                    meta.name,
                    slot.size,
                    meta.size
                );
            }
        }

        Ok(Self {
            path,
            bytes,
            slots,
        })
    }

    pub fn save_with_changes(&self, output: impl AsRef<Path>, changes: &[Change]) -> Result<PathBuf> {
        if changes.is_empty() {
            bail!("no hay cambios que guardar");
        }
        let mut out = self.bytes.clone();
        for change in changes {
            let slot = self
                .slots
                .get(&change.var)
                .with_context(|| format!("variable {} no presente en la imagen", change.var))?;
            if change.offset + change.width > slot.size {
                bail!(
                    "{} @ 0x{:X}+{}: fuera del cuerpo de la imagen",
                    change.var,
                    change.offset,
                    change.width
                );
            }
            let after = hex::decode(&change.after).context("hex after inválido")?;
            if after.len() != change.width {
                bail!("longitud after inválida para {} @ 0x{:X}", change.var, change.offset);
            }
            out[slot.offset + change.offset..slot.offset + change.offset + change.width]
                .copy_from_slice(&after);
        }

        let output = output.as_ref().to_path_buf();
        fs::write(&output, &out)
            .with_context(|| format!("no se pudo escribir {}", output.display()))?;
        Ok(output)
    }

    pub fn default_output_path(&self) -> PathBuf {
        let stem = self
            .path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("08819");
        self.path.with_file_name(format!("{}_mod.bin", stem))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Catalog, Change};

    #[test]
    fn image_is_parsed_and_patchable() {
        let cat = Catalog::load().unwrap();
        let path = &default_image_path();
        if !path.exists() {
            return;
        }
        let img = BiosImage::open(path, &cat.variables).unwrap();
        let slot = img.slots.get("Timeout").unwrap();
        let before = img.bytes[slot.offset..slot.offset + 2].to_vec();
        let after = vec![before[0].wrapping_add(1), before[1]];
        let change = Change {
            var: "Timeout".into(),
            guid: "8BE4DF61-93CA-11D2-AA0D-00E098032B8C".into(),
            offset: 0,
            width: 2,
            before: hex::encode(&before),
            after: hex::encode(&after),
        };
        let out = std::env::temp_dir().join("hp-nvram-editor-test-mod.bin");
        img.save_with_changes(&out, &[change]).unwrap();
        let modified = fs::read(&out).unwrap();
        assert_eq!(
            &modified[slot.offset..slot.offset + 2],
            after.as_slice()
        );
        let _ = fs::remove_file(&out);
    }
}
