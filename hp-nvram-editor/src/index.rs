//! Índice inmutable del catálogo: búsqueda, formularios y grupos.
//!
//! Se calcula una vez al arrancar para que dibujar un fotograma no tenga que
//! recorrer los 3981 ajustes.
use crate::model::{Catalog, is_key_setting};
use std::collections::HashMap;

pub const GROUPS: [&str; 10] = [
    "Procesador",
    "Gráficos",
    "Memoria",
    "PCIe y almacenamiento",
    "Seguridad",
    "Red",
    "USB y Thunderbolt",
    "Dispositivos",
    "Energía y térmica",
    "Otros",
];

pub struct Form {
    pub name: String,
    /// Posición en `GROUPS`.
    pub group: usize,
    /// Ajustes del formulario, ordenados por offset.
    pub settings: Vec<usize>,
}

pub struct Index {
    /// Texto en minúsculas de cada ajuste sobre el que se busca.
    haystack: Vec<String>,
    /// Ajustes ordenados por formulario y offset.
    ordered: Vec<usize>,
    /// Formularios ordenados por grupo y nombre.
    pub forms: Vec<Form>,
    pub keys: Vec<usize>,
    by_var: HashMap<String, Vec<usize>>,
}

/// Grupo de la barra lateral al que pertenece un formulario.
fn group_of(form: &str) -> usize {
    let f = form.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| f.contains(w));
    // La memoria va primero: «Memory Overclocking» no es del procesador.
    if has(&["memory", "2lm", "imr "]) {
        2
    } else if f == "ring"
        || has(&[
            "cpu",
            "processor",
            "p-state",
            "turbo",
            "tdp",
            "bclk",
            "vr settings",
            "core disable",
            "uncore",
            "voltage",
            "fivr",
            "overclock",
            "power limit",
            "power & perf",
        ])
    {
        0
    } else if f == "gt" || f.starts_with("gt ") || has(&["graphic", "gfx", "lcd", "display"]) {
        1
    } else if f.starts_with("link")
        || has(&[
            "pci",
            "vmd",
            "sata",
            "peg ",
            "gen3",
            "gen4",
            "dmi",
            "hard drive",
            "smart",
            "flash",
            "option rom",
        ])
    {
        3
    } else if has(&["secur", "trusted", "ptt", "guard", "rollback", "fips", "key man"]) {
        4
    } else if has(&["connectivity", "network", "wwan", "amt ", "cira", "asf "]) {
        5
    } else if has(&["usb", "thunderbolt", "itbt", "tcss"]) {
        6
    } else if has(&[
        "audio", "camera", "serial", "sdio", "ish ", "built-in", "thc", "sio ",
    ]) {
        7
    } else if has(&["acpi", "thermal", "power", "acoustic"]) {
        8
    } else {
        9
    }
}

impl Index {
    pub fn new(catalog: &Catalog) -> Self {
        let settings = &catalog.settings;
        let haystack = settings
            .iter()
            .map(|s| {
                format!(
                    "{}\n{}\n{}\n{}\n0x{:x}\n{}",
                    s.name, s.var, s.form, s.help, s.offset, s.offset
                )
                .to_lowercase()
            })
            .collect();

        let mut ordered: Vec<usize> = (0..settings.len()).collect();
        ordered.sort_by(|&a, &b| {
            (&settings[a].form, settings[a].offset).cmp(&(&settings[b].form, settings[b].offset))
        });

        let mut forms: Vec<Form> = Vec::new();
        for &i in &ordered {
            let name = &settings[i].form;
            match forms.last_mut() {
                Some(form) if form.name == *name => form.settings.push(i),
                _ => forms.push(Form {
                    name: name.clone(),
                    group: group_of(name),
                    settings: vec![i],
                }),
            }
        }
        forms.sort_by_cached_key(|f| (f.group, f.name.to_lowercase()));

        let keys = ordered
            .iter()
            .copied()
            .filter(|&i| is_key_setting(&settings[i]))
            .collect();

        let mut by_var: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, s) in settings.iter().enumerate() {
            by_var.entry(s.var.clone()).or_default().push(i);
        }

        Self {
            haystack,
            ordered,
            forms,
            keys,
            by_var,
        }
    }

    /// Ajustes que contienen todas las palabras de la consulta.
    pub fn search(&self, query: &str) -> Vec<usize> {
        let query = query.to_lowercase();
        let terms: Vec<&str> = query.split_whitespace().collect();
        self.ordered
            .iter()
            .copied()
            .filter(|&i| terms.iter().all(|t| self.haystack[i].contains(t)))
            .collect()
    }

    /// Ordena por formulario y offset un conjunto de ajustes.
    pub fn sorted(&self, contains: impl Fn(usize) -> bool) -> Vec<usize> {
        self.ordered.iter().copied().filter(|&i| contains(i)).collect()
    }

    /// Ajustes que leen bytes de una variable.
    pub fn settings_of(&self, var: &str) -> &[usize] {
        self.by_var.get(var).map_or(&[], Vec::as_slice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index() -> (Catalog, Index) {
        let catalog = Catalog::load().unwrap();
        let index = Index::new(&catalog);
        (catalog, index)
    }

    #[test]
    fn every_setting_is_reachable_once() {
        let (catalog, index) = index();
        let mut all: Vec<usize> = index.forms.iter().flat_map(|f| f.settings.clone()).collect();
        all.sort_unstable();
        assert_eq!(all, (0..catalog.settings.len()).collect::<Vec<_>>());
        assert_eq!(index.forms.len(), 180);
        assert_eq!(index.keys.len(), 20);
        for group in 0..GROUPS.len() {
            assert!(index.forms.iter().any(|f| f.group == group), "{group}");
        }
    }

    #[test]
    fn groups_match_their_topic() {
        for (form, group) in [
            ("CPU Configuration", "Procesador"),
            ("Ring", "Procesador"),
            ("Memory Overclocking Menu", "Memoria"),
            ("Memory Thermal Configuration", "Memoria"),
            ("Graphics Configuration", "Gráficos"),
            ("GT - Power Management Control", "Gráficos"),
            ("Link0 options", "PCIe y almacenamiento"),
            ("Secure Boot", "Seguridad"),
            ("AMT Options", "Red"),
            ("USB Configuration", "USB y Thunderbolt"),
            ("Serial IO I2C0 Settings", "Dispositivos"),
            ("Debug", "Otros"),
        ] {
            assert_eq!(GROUPS[group_of(form)], group, "{form}");
        }
    }

    /// La búsqueda anterior comparaba la consulta con cada campo por separado.
    #[test]
    fn search_keeps_every_previous_result() {
        let (catalog, index) = index();
        for q in ["dvmt", "Power Limit", "0x84", "132", "cpusetup", "no-existe"] {
            let found = index.search(q);
            let lower = q.to_lowercase();
            for (i, s) in catalog.settings.iter().enumerate() {
                let old = [&s.name, &s.var, &s.form, &s.help]
                    .iter()
                    .any(|t| t.to_lowercase().contains(&lower))
                    || format!("0x{:x}", s.offset).contains(&lower)
                    || s.offset.to_string().contains(&lower);
                assert!(!old || found.contains(&i), "{q}: falta {}", s.name);
            }
        }
        assert!(index.search("no-existe").is_empty());
        assert!(!index.search("pre-allocated dvmt").is_empty());
    }
}
