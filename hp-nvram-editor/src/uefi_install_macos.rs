//! Instalación del helper UEFI en macOS, lanzado desde el selector de OpenCore.
//!
//! No se usa `BootNext`: OpenCore redirige las variables `Boot*` a su propio
//! espacio (`RequestBootVarRouting`), así que el firmware no llegaría a verlo.
use anyhow::{Context, Result, bail};
use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::macos::{self, OpenCoreEsp};
use crate::model::{Catalog, Machine, read_live_var};

pub const HELPER_PATH: &str = "/usr/local/lib/hp-nvram-editor/hp-nvram-uefi.efi";
pub const ELEVATION_TOOL: &str = "osascript";
pub const PENDING_LABEL: &str = "Parche pendiente · Cancelar";
pub const CANCELLED_MESSAGE: &str = "Parche UEFI pendiente cancelado.";
pub const REBOOT_HELP: &str = "Reinicia y elige «HP NVRAM Apply» en el selector de OpenCore (si no aparece, pulsa Espacio). El helper aplica las variables una sola vez y reinicia.";
/// Aviso obligatorio antes de programar una escritura.
pub const EXTRA_WARNING: Option<&str> = Some(
    "macOS no puede leer la versión del BIOS. Los valores de fábrica coinciden con F.30, pero confirma en BIOS Setup (F10) que la versión es F.30 antes de continuar.",
);

const PENDING_LOG: &str = "PENDIENTE:";

pub fn elevated(exe: &Path, args: &[&OsStr]) -> Command {
    macos::elevated(exe, args)
}

fn require_root(option: &str) -> Result<()> {
    if unsafe { libc::geteuid() } != 0 {
        bail!("{option} debe ejecutarse como root (usa sudo)");
    }
    Ok(())
}

fn marker_path() -> Option<PathBuf> {
    Some(macos::data_dir()?.join("pending"))
}

/// El ESP no se puede consultar sin root, así que se recuerda el último estado.
pub fn has_pending_bootnext() -> bool {
    marker_path().is_some_and(|p| p.exists())
}

pub fn set_pending(pending: bool) {
    let Some(path) = marker_path() else { return };
    if pending {
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(&path, b"");
    } else {
        let _ = fs::remove_file(&path);
    }
}

pub fn log_is_pending(log: &str) -> bool {
    log.starts_with(PENDING_LOG)
}

/// Leer el ESP exige montarlo como root, así que nunca hay acceso directo.
pub fn esp_dir() -> Result<PathBuf> {
    bail!("la partición EFI requiere permisos de administrador")
}

fn remove_if_present(path: &Path) -> Result<bool> {
    match fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e).with_context(|| format!("no se pudo borrar {}", path.display())),
    }
}

pub fn read_log() -> Result<String> {
    require_root("--uefi-log")?;
    let esp = OpenCoreEsp::find()?;
    let dir = esp.work_dir();
    if dir.join("patch.bin").exists() {
        return Ok(format!(
            "{PENDING_LOG} el parche sigue sin aplicarse.\n\n{REBOOT_HELP}"
        ));
    }
    match fs::read_to_string(dir.join("result.txt")) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(
            "Todavía no hay resultados. Aparecerán aquí cuando apliques cambios y reinicies."
                .to_string(),
        ),
        Err(e) => Err(e).context("no se pudo leer result.txt"),
    }
}

pub fn cancel() -> Result<()> {
    require_root("--cancel-uefi")?;
    let esp = OpenCoreEsp::find()?;
    if remove_if_present(&esp.work_dir().join("patch.bin"))? {
        println!("Parche pendiente eliminado.");
    } else {
        println!("No había ningún parche pendiente.");
    }
    Ok(())
}

/// Comprueba el equipo y que el parche solo contiene variables del catálogo.
fn validate(patch: &[u8]) -> Result<()> {
    let catalog = Catalog::load()?;
    Machine::read()
        .validate(&catalog)
        .map_err(|e| anyhow::anyhow!(e))?;
    for meta in &catalog.variables {
        read_live_var(meta)?;
    }
    check_patch(patch, &catalog)
}

fn check_patch(patch: &[u8], catalog: &Catalog) -> Result<()> {
    fn take<'a>(rest: &mut &'a [u8], len: usize) -> Result<&'a [u8]> {
        if rest.len() < len {
            bail!("parche UEFI truncado");
        }
        let (head, tail) = rest.split_at(len);
        *rest = tail;
        Ok(head)
    }
    let mut rest = patch;
    if take(&mut rest, 4)? != b"HPNV" || take(&mut rest, 2)? != 1u16.to_le_bytes() {
        bail!("cabecera del parche UEFI inválida");
    }
    let count = u16::from_le_bytes(take(&mut rest, 2)?.try_into()?);
    if count == 0 {
        bail!("el parche UEFI está vacío");
    }
    for _ in 0..count {
        let guid = take(&mut rest, 16)?;
        let attrs = u32::from_le_bytes(take(&mut rest, 4)?.try_into()?);
        let name_len = u16::from_le_bytes(take(&mut rest, 2)?.try_into()?) as usize;
        let units: Vec<u16> = take(&mut rest, name_len)?
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let name = String::from_utf16(&units).context("nombre de variable inválido")?;
        let name = name.trim_end_matches('\0');
        let data_len = u32::from_le_bytes(take(&mut rest, 4)?.try_into()?) as usize;
        take(&mut rest, data_len)?;
        let meta = catalog
            .var(name)
            .with_context(|| format!("variable no permitida: {name}"))?;
        if crate::model::guid_to_efi_bytes(&meta.guid)?.as_slice() != guid
            || meta.size != data_len
            || meta.attrs != attrs
        {
            bail!("{name}: GUID, tamaño o atributos inesperados");
        }
    }
    if !rest.is_empty() {
        bail!("el parche UEFI contiene datos sobrantes");
    }
    Ok(())
}

pub fn install(patch: &Path) -> Result<()> {
    require_root("--install-uefi")?;
    let patch = fs::read(patch).with_context(|| format!("no existe {}", patch.display()))?;
    let helper = fs::read(HELPER_PATH)
        .with_context(|| format!("no existe el helper UEFI {HELPER_PATH}"))?;
    if !helper.starts_with(b"MZ") {
        bail!("{HELPER_PATH} no es un ejecutable UEFI");
    }
    validate(&patch)?;

    let esp = OpenCoreEsp::find()?;
    macos::check_opencore_config(&esp.config_path())?;

    let tool = esp.tool_path();
    let dir = esp.work_dir();
    for parent in [tool.parent().unwrap_or(&dir), &dir] {
        fs::create_dir_all(parent)
            .with_context(|| format!("no se pudo crear {}", parent.display()))?;
    }
    macos::write_file(&tool, &helper)?;
    // El resultado anterior no debe confundirse con el de este parche.
    remove_if_present(&dir.join("result.txt"))?;
    // El parche va al final: sin él, el helper no escribe nada.
    macos::write_file(&dir.join("patch.bin"), &patch)?;
    println!("Helper y parche instalados en la partición EFI.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::guid_to_efi_bytes;

    fn patch(name: &str, guid: &str, attrs: u32, data: &[u8]) -> Vec<u8> {
        let mut out = b"HPNV\x01\x00\x01\x00".to_vec();
        out.extend(guid_to_efi_bytes(guid).unwrap());
        out.extend(attrs.to_le_bytes());
        let units: Vec<u16> = name.encode_utf16().chain([0]).collect();
        out.extend(((units.len() * 2) as u16).to_le_bytes());
        out.extend(units.iter().flat_map(|u| u.to_le_bytes()));
        out.extend((data.len() as u32).to_le_bytes());
        out.extend(data);
        out
    }

    #[test]
    fn patch_must_match_catalog() {
        let cat = Catalog::load().unwrap();
        let meta = cat.var("Timeout").unwrap();
        let good = patch("Timeout", &meta.guid, meta.attrs, &[5, 0]);
        assert!(check_patch(&good, &cat).is_ok());
        assert!(check_patch(&good[..good.len() - 1], &cat).is_err());
        let mut extra = good.clone();
        extra.push(0);
        assert!(check_patch(&extra, &cat).is_err());
        for bad in [
            patch("BootOrder", &meta.guid, meta.attrs, &[5, 0]),
            patch("Timeout", &meta.guid, meta.attrs, &[5]),
            patch("Timeout", &meta.guid, 0, &[5, 0]),
            patch("Timeout", &cat.var("Setup").unwrap().guid, meta.attrs, &[5, 0]),
            b"HPNV\x01\x00\x00\x00".to_vec(),
        ] {
            assert!(check_patch(&bad, &cat).is_err());
        }
    }
}
