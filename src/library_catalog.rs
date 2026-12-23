//! Read-only scan of Altium, KiCad and Cadence library folders.
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
#[derive(Clone, Debug, Default)]
pub struct LibraryPart {
    pub id: String,
    pub name: String,
    pub description: String,
}

impl LibraryPart {
    /// Stable key for the UI's tick boxes. LCSC ids are enough when present;
    /// libraries without ids (plain KiCad/Altium libraries) are selected by
    /// their component name instead.
    pub fn key(&self) -> String {
        let id = self.id.trim();
        if id.is_empty() {
            format!("name:{}", self.name)
        } else {
            format!("id:{}", id.to_ascii_uppercase())
        }
    }
}

#[derive(Clone, Debug)]
pub struct LibraryEntry {
    /// Unique key for the UI (directory + library name).
    pub key: String,
    pub name: String,
    /// `altium`, `kicad` or `cadence`.
    pub target: String,
    pub directory: PathBuf,
    pub parts: Vec<LibraryPart>,
    /// The files / folders that make up this library, for inspection and merge.
    pub files: Vec<PathBuf>,
}

impl LibraryEntry {
    pub fn part_ids(&self) -> Vec<String> {
        let mut ids = BTreeSet::new();
        for part in &self.parts {
            if !part.id.trim().is_empty() {
                ids.insert(part.id.trim().to_ascii_uppercase());
            }
        }
        ids.into_iter().collect()
    }
}

fn file_ext(path: &Path) -> String {
    path.extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn is_kicad_item(path: &Path) -> bool {
    let ext = file_ext(path);
    match ext.as_str() {
        "kicad_sym" => path.is_file(),
        "pretty" | "3dshapes" => path.is_dir(),
        _ => false,
    }
}

fn is_altium_item(path: &Path) -> bool {
    matches!(file_ext(path).as_str(), "schlib" | "pcblib") && path.is_file()
}

fn is_cadence_item(path: &Path) -> bool {
    file_ext(path) == "olb" && path.is_file()
}

fn item_stem(path: &Path) -> String {
    path.file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_string()
}

fn list_entries(dir: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = fs::read_dir(dir)
        .map(|read| {
            read.filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .collect()
        })
        .unwrap_or_default();
    paths.sort();
    paths
}

fn part_from_row(row: crate::library_tools::LibraryRow) -> LibraryPart {
    let mut id = row.id.trim().to_string();
    if id.is_empty() {
        for key in [
            "LCSC Part",
            "LCSC",
            "LCSC Part Number",
            "Supplier Part Number 1",
            "SEEX_COMPONENT_ID",
            "NPNP_COMPONENT_ID",
        ] {
            if let Some(value) = row.properties.get(key).filter(|v| !v.trim().is_empty()) {
                id = value.trim().to_string();
                break;
            }
        }
    }
    if id.is_empty() {
        if let Some(found) = crate::extract::extract_lcsc_ids(&row.name).first() {
            id = found.clone();
        }
    }
    LibraryPart {
        id,
        name: row.name,
        description: row.description,
    }
}

pub(crate) fn inspect_parts(target: &str, files: &[PathBuf]) -> Vec<LibraryPart> {
    let mut parts: Vec<LibraryPart> = Vec::new();
    if target != "cadence" {
        let wanted = match target {
            "kicad" => "kicad_sym",
            _ => "schlib",
        };
        let source = files
            .iter()
            .find(|path| file_ext(path) == wanted)
            .or_else(|| {
                files
                    .iter()
                    .find(|path| matches!(file_ext(path).as_str(), "schlib" | "pcblib"))
            });
        if let Some(source) = source {
            if let Ok(inspection) = crate::library_tools::read_library(source) {
                for row in inspection.rows {
                    parts.push(part_from_row(row));
                }
            }
        }
    }

    // Altium footprints are named after the package, not the schematic
    // symbol, and are linked from the symbol's implementation records. Add
    // footprint-only library entries (for example leftovers from an older
    // removal) so they can be inspected and removed too.
    if target == "altium" {
        let schlibs: Vec<&PathBuf> = files
            .iter()
            .filter(|path| file_ext(path) == "schlib" && path.is_file())
            .collect();
        if !schlibs.is_empty() {
            let mut referenced: BTreeSet<String> = BTreeSet::new();
            for file in &schlibs {
                if let Ok(records) = crate::altium::merge::read_schlib_records(file) {
                    for record in records {
                        for name in crate::altium::merge::schlib_footprint_model_names(&record.data)
                        {
                            referenced.insert(name.trim().to_ascii_lowercase());
                        }
                    }
                }
            }
            for file in files {
                if file_ext(file) != "pcblib" || !file.is_file() {
                    continue;
                }
                let Ok(inspection) = crate::library_tools::read_library(file) else {
                    continue;
                };
                for row in inspection.rows {
                    let name = row.name.trim();
                    if name.is_empty()
                        || referenced.contains(&name.to_ascii_lowercase())
                        || parts
                            .iter()
                            .any(|part| part.name.eq_ignore_ascii_case(name))
                    {
                        continue;
                    }
                    parts.push(LibraryPart {
                        id: String::new(),
                        name: row.name,
                        description: row.description,
                    });
                }
            }
        }
    }

    // Footprint-only KiCad libraries (.pretty without a .kicad_sym) still get
    // a component list, one row per .kicad_mod, so they can be browsed and
    // edited like any other library.
    if parts.is_empty() && target == "kicad" {
        let mut mod_files: Vec<PathBuf> = Vec::new();
        for item in files {
            if file_ext(item) != "pretty" || !item.is_dir() {
                continue;
            }
            let Ok(read) = fs::read_dir(item) else {
                continue;
            };
            for child in read.flatten() {
                let path = child.path();
                if path.is_file() && file_ext(&path) == "kicad_mod" {
                    mod_files.push(path);
                }
            }
        }
        mod_files.sort();
        for path in mod_files {
            if let Ok(inspection) = crate::library_tools::read_library(&path) {
                for row in inspection.rows {
                    parts.push(part_from_row(row));
                }
            }
        }
    }

    parts
}

/// Scans `roots` (up to three nested folder levels deep) for recognizable
/// Altium, KiCad and Cadence library files.
pub fn scan(roots: &[String]) -> Vec<LibraryEntry> {
    let mut entries: BTreeMap<String, LibraryEntry> = BTreeMap::new();
    for root in roots {
        let root = root.trim();
        if root.is_empty() {
            continue;
        }
        let path = Path::new(root);
        if path.is_dir() {
            scan_dir(path, 0, &mut entries);
        }
    }
    let mut list: Vec<LibraryEntry> = entries.into_values().collect();
    list.sort_by(|a, b| {
        a.directory
            .to_string_lossy()
            .to_lowercase()
            .cmp(&b.directory.to_string_lossy().to_lowercase())
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    list
}

/// Find only the selected library and its siblings in the same folder.
pub(crate) fn for_edit(path: &Path) -> crate::Result<LibraryEntry> {
    use crate::AppError;
    if path.is_symlink() {
        return Err(AppError::Other(
            "Choose the actual library path to edit".into(),
        ));
    }
    let path = path.canonicalize()?;
    let dir = path
        .parent()
        .ok_or_else(|| AppError::Other("Expected a library path".into()))?;
    let mut entries = BTreeMap::new();
    scan_dir(dir, 3, &mut entries);
    let entry = entries
        .into_values()
        .find(|e| e.files.contains(&path))
        .ok_or_else(|| AppError::Other("Select a library file or .pretty directory".into()))?;
    if entry.target == "cadence" {
        return Err(AppError::Other("Cadence libraries are read-only".into()));
    }
    let mut extensions = BTreeSet::new();
    for file in &entry.files {
        if file.is_symlink() || !extensions.insert(file_ext(file)) {
            return Err(AppError::Other(
                "Ambiguous or linked library files. Choose a unique library.".into(),
            ));
        }
        if file.is_file() {
            crate::library_tools::read_library(file)?;
        }
    }
    Ok(entry)
}

fn scan_dir(dir: &Path, depth: usize, entries: &mut BTreeMap<String, LibraryEntry>) {
    let items = list_entries(dir);

    // Group recognized files by stem into libraries: `name.kicad_sym` with
    // `name.pretty` / `name.3dshapes`, `name.SchLib` with `name.PcbLib`, or
    // `name.olb`.
    let mut inferred: BTreeMap<(String, String), Vec<PathBuf>> = BTreeMap::new();
    for item in &items {
        if is_kicad_item(item) {
            let stem = item_stem(item);
            inferred
                .entry(("kicad".to_string(), stem.to_ascii_lowercase()))
                .or_default()
                .push(item.clone());
        } else if is_altium_item(item) {
            let stem = item_stem(item);
            inferred
                .entry(("altium".to_string(), stem.to_ascii_lowercase()))
                .or_default()
                .push(item.clone());
        } else if is_cadence_item(item) {
            let stem = item_stem(item);
            inferred
                .entry(("cadence".to_string(), stem.to_ascii_lowercase()))
                .or_default()
                .push(item.clone());
        }
    }
    for ((target, lower_name), mut files) in inferred {
        files.sort();
        let name = files
            .iter()
            .map(|path| item_stem(path))
            .find(|stem| !stem.trim().is_empty())
            .unwrap_or_else(|| lower_name.clone());
        let parts = inspect_parts(&target, &files);
        let dir_text = crate::util::display_path(dir);
        let key = format!("{dir_text}::{target}::{}", name.to_ascii_lowercase());
        entries.insert(
            key.clone(),
            LibraryEntry {
                key,
                name,
                target,
                directory: dir.to_path_buf(),
                parts,
                files,
            },
        );
    }

    if depth >= 3 {
        return;
    }
    for item in &items {
        if item.is_symlink() || !item.is_dir() {
            continue;
        }
        let file_name = item.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if file_name.starts_with('.')
            || matches!(
                file_ext(item).as_str(),
                "pretty" | "3dshapes" | "step" | "git"
            )
        {
            continue;
        }
        scan_dir(item, depth + 1, entries);
    }
}

pub fn valid_library_name(name: &str) -> bool {
    let name = name.trim();
    !name.is_empty()
        && !name.chars().any(|ch| {
            ch.is_control() || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
        })
        && name != "."
        && name != ".."
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_root(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "seex-libcatalog-{tag}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn scan_groups_kicad_libraries_without_changing_the_folder() {
        let root = temp_root("scan");
        let lib_dir = root.join("out");
        fs::create_dir_all(&lib_dir).unwrap();
        let symbol = "(kicad_symbol_lib (version 20231120) (generator test)\n\
            (symbol \"Handmade\" (property \"LCSC\" \"C2040\") (property \"Description\" \"A part\")\n\
            (symbol \"Handmade_0_1\" (rectangle (start 0 0) (end 1 1)))))";
        fs::write(lib_dir.join("lib.kicad_sym"), symbol).unwrap();
        fs::create_dir_all(lib_dir.join("lib.pretty")).unwrap();
        let old_manifest = lib_dir.join("lib.seex-library.json");
        fs::write(&old_manifest, "{}").unwrap();

        let old_dir = root.join("old");
        fs::create_dir_all(&old_dir).unwrap();
        fs::write(old_dir.join("legacy.kicad_sym"), symbol).unwrap();

        let entries = scan(&[root.to_string_lossy().to_string()]);
        assert_eq!(entries.len(), 2, "two KiCad libraries are found");
        assert!(
            old_manifest.exists(),
            "scanning must leave all files intact"
        );
        let out = entries
            .iter()
            .find(|entry| entry.directory == lib_dir)
            .unwrap();
        assert_eq!(out.name, "lib");
        assert_eq!(out.target, "kicad");
        assert_eq!(out.parts.len(), 1);
        assert_eq!(out.parts[0].id, "C2040");
        assert_eq!(out.parts[0].description, "A part");
        let legacy = entries
            .iter()
            .find(|entry| entry.directory == old_dir)
            .unwrap();
        assert_eq!(legacy.name, "legacy");
        assert_eq!(legacy.parts[0].id, "C2040");
        fs::remove_dir_all(root).unwrap();
    }
}
