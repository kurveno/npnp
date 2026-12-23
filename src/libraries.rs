//! Terminal entry points for local library management.
use crate::cli::LibraryCommands;
use crate::error::{AppError, Result};
use crate::{library_catalog, library_edit, library_tools, text_export};
use std::path::Path;

pub(crate) fn run(command: LibraryCommands) -> Result<()> {
    match command {
        LibraryCommands::List { input } => {
            std::fs::read_dir(&input)?;
            let entries = library_catalog::scan(&[input.to_string_lossy().into_owned()]);
            if entries.is_empty() {
                println!("No supported libraries found.");
            }
            for entry in entries {
                println!(
                    "{} | {} | {}",
                    entry.target,
                    entry.name,
                    entry.directory.display()
                );
                for path in &entry.files {
                    println!("  {}", path.display());
                }
                for part in entry.parts {
                    println!("  {} | {} | {}", part.id, part.name, part.description);
                }
            }
        }
        LibraryCommands::Inspect {
            file,
            output,
            force,
        } => {
            let library = library_tools::read_library(&file)?;
            if let Some(path) = output {
                let format = text_export::report_format(&file, &path, force)?;
                library.export(&path, format)?;
                println!("Report saved: {}", path.display());
            } else {
                println!("{}", library.report());
            }
        }
        LibraryCommands::Register { input, name } => register(&input, &name)?,
        LibraryCommands::Remove {
            library,
            parts,
            apply,
        } => remove(&library, &parts, apply)?,
    }
    Ok(())
}

pub(crate) fn register(directory: &Path, name: &str) -> Result<()> {
    if !library_catalog::valid_library_name(name) || name != name.trim() {
        return Err(AppError::Other("Invalid KiCad library name".into()));
    }
    if !directory.join(format!("{name}.kicad_sym")).is_file()
        && !directory.join(format!("{name}.pretty")).is_dir()
        && !directory.join(format!("{name}.3dshapes")).is_dir()
    {
        return Err(AppError::Other(format!(
            "KiCad library {name} not found in {}",
            directory.display()
        )));
    }
    let note = crate::kicad::register::register_local(name, directory).map_err(AppError::Other)?;
    println!(
        "{}",
        note.as_deref()
            .unwrap_or("KiCad registration is already current.")
    );
    Ok(())
}

fn remove(library: &Path, parts: &[String], apply: bool) -> Result<()> {
    let entry = library_catalog::for_edit(library)?;
    let mut selected: Vec<&library_catalog::LibraryPart> = Vec::new();
    for requested in parts {
        let matches: Vec<_> = entry
            .parts
            .iter()
            .filter(|p| {
                p.name.eq_ignore_ascii_case(requested)
                    || (!p.id.is_empty() && p.id.eq_ignore_ascii_case(requested))
            })
            .collect();
        if matches.is_empty() {
            return Err(AppError::Other(format!(
                "Part '{requested}' not found in {}",
                library.display()
            )));
        }
        for part in matches {
            if !selected.iter().any(|p| std::ptr::eq(*p, part)) {
                selected.push(part);
            }
        }
    }
    for part in &selected {
        println!("Selected: {} {}", part.id, part.name);
    }
    if !apply {
        println!(
            "Preview only. --apply also removes derived symbols and unused linked footprints and models."
        );
        return Ok(());
    }
    let selected: Vec<_> = selected.into_iter().cloned().collect();
    let result = library_edit::remove_parts(&entry, &selected)?;
    println!("Files changed: {}", result.files_changed);
    Ok(())
}
