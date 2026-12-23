//! Portable sources share the native exporter's part conversion and model placement.
use super::*;
use crate::cadence::allegro::library_script;
use crate::cadence::tools::package_names;

pub async fn export_sources(
    options: CadenceBatchOptions,
    append: bool,
) -> Result<CadenceBatchSummary> {
    validate_options(&options)?;
    let output = std::path::absolute(&options.output)?;
    let mut layout =
        CadenceLayout::resolve(&output, &options.library_name, &CadencePaths::default());
    let name = &layout.name;
    layout.olb = output.join(format!("{name}.olb"));
    layout.footprint_dir = output.join(format!("{name}_allegro"));
    layout.padstack_dir = layout.footprint_dir.clone();
    layout.model_dir = output.join(format!("{name}_step"));
    layout.sort_symbols = false;
    let xml = output.join(format!("{name}.xml"));
    let export = &options.export;
    if !append
        && !export.force
        && ((export.targets_symbol() && xml.exists())
            || (export.targets_footprint() && !file_stems(&layout.footprint_dir, "il").is_empty())
            || (export.targets_model_3d()
                && !export.targets_footprint()
                && !file_stems(&layout.model_dir, "step").is_empty()))
    {
        return Err(AppError::Other(
            "Cadence sources already exist. Use --append or --force.".into(),
        ));
    }
    let existing = if export.targets_symbol() && xml.exists() {
        Some(fs::read_to_string(&xml)?)
    } else {
        None
    };
    let mut summary = CadenceBatchSummary {
        total: options.ids.len(),
        output: output.clone(),
        ..Default::default()
    };
    let (parts, error) = convert_components(
        &options,
        &layout,
        options.ids.clone(),
        Arc::new(LibraryModels::default()),
        &mut summary,
    )
    .await;
    if parts.is_empty() || (error.is_some() && !options.continue_on_error) {
        return Err(error.unwrap_or_else(|| AppError::Other("No Cadence sources generated".into())));
    }
    fs::create_dir_all(&output)?;
    if export.targets_footprint() {
        fs::create_dir_all(&layout.footprint_dir)?;
    }
    let mut fragments = Vec::new();
    for part in &parts {
        if let Some((footprint, script)) = &part.footprint {
            if footprint.eq_ignore_ascii_case(name) {
                return Err(AppError::Other(
                    "Footprint and library scripts have the same name. Choose a different --name."
                        .into(),
                ));
            }
            let path = layout.footprint_dir.join(format!("{footprint}.il"));
            if export.force || !path.exists() {
                fs::write(path, script)?;
                summary.footprints_built += 1;
            }
        }
        if let Some(fragment) = &part.part_xml {
            fragments.push(fragment.clone());
        }
        record_success(&mut summary, part);
    }
    if export.targets_symbol() {
        let (document, added) = merge_packages(name, existing.as_deref(), fragments, export.force)?;
        if added > 0 {
            crate::text_export::write(&xml, document.as_bytes())?;
        }
        summary.parts_added = added;
        summary.generated_files.push(xml);
    }
    if export.targets_footprint() {
        let mut names = Vec::new();
        for item in fs::read_dir(&layout.footprint_dir)? {
            let path = item?.path();
            if path.is_file()
                && has_extension(&path, "il")
                && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
                && !stem.eq_ignore_ascii_case(name)
            {
                names.push(stem.to_owned());
            }
        }
        names.sort();
        let script = layout.footprint_dir.join(format!("{name}.il"));
        fs::write(&script, library_script(name, &layout.footprint_dir, &names))?;
        summary
            .generated_files
            .extend([layout.footprint_dir, script]);
    }
    if export.targets_model_3d() && layout.model_dir.exists() {
        summary.generated_files.push(layout.model_dir);
    }
    Ok(summary)
}

/// Preserve defaults and hand-edited packages when appending to a Capture library.
fn merge_packages(
    name: &str,
    existing: Option<&str>,
    fragments: Vec<String>,
    force: bool,
) -> Result<(String, usize)> {
    let Some(xml) = existing else {
        let count = fragments.len();
        return Ok((
            render_library_xml(&format!("{name}.olb"), &fragments),
            count,
        ));
    };
    let invalid = || AppError::Other("Cannot append to malformed Capture XML".into());
    let mut new = BTreeMap::new();
    for part in fragments {
        let key = package_names(&part)
            .pop()
            .ok_or_else(invalid)?
            .to_ascii_uppercase();
        new.insert(key, part);
    }
    let mut document = String::new();
    let mut rest = xml;
    let mut added = 0;
    while let Some(start) = rest.find("<Package>") {
        document.push_str(&rest[..start]);
        rest = &rest[start..];
        let end = rest.find("</Package>").ok_or_else(invalid)? + "</Package>".len();
        let key = package_names(&rest[..end])
            .pop()
            .ok_or_else(invalid)?
            .to_ascii_uppercase();
        match new.remove(&key) {
            Some(replacement) if force => {
                document.push_str(&replacement);
                added += 1;
            }
            _ => document.push_str(&rest[..end]),
        }
        rest = &rest[end..];
    }
    let end = rest.rfind("</Lib>").ok_or_else(invalid)?;
    document.push_str(&rest[..end]);
    added += new.len();
    for part in new.values() {
        document.push_str(&part);
    }
    document.push_str(&rest[end..]);
    Ok((document, added))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_append_preserves_entries_and_replaces_only_on_force() {
        let xml = r#"<Lib attr="custom"><Package><Defn name="A"/>old</Package></Lib>"#;
        let parts = vec![
            r#"<Package><Defn name="A"/>new</Package>"#.into(),
            r#"<Package><Defn name="B"/></Package>"#.into(),
        ];
        for force in [false, true] {
            let (merged, count) = merge_packages("Parts", Some(xml), parts.clone(), force).unwrap();
            assert_eq!(count, if force { 2 } else { 1 });
            assert_eq!(package_names(&merged), ["A", "B"]);
            assert_eq!(merged.contains("new"), force);
            assert_eq!(merged.contains("old"), !force);
            assert!(merged.contains("custom"));
        }
    }
}
