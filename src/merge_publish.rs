//! Stage a complete library set beside the outputs so a failed merge can roll back.
use crate::error::{AppError, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static STAGE_ID: AtomicU64 = AtomicU64::new(0);

pub(crate) fn publish(
    parent: &Path,
    outputs: &[PathBuf],
    force: bool,
    prepare: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    if outputs.iter().any(|path| path.file_name().is_none()) {
        return Err(AppError::Other("Missing merge output name".into()));
    }
    fs::create_dir_all(parent)?;
    let stage = loop {
        let id = STAGE_ID.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(".npnp-merge-{}-{id}", std::process::id()));
        match fs::create_dir(&candidate) {
            Ok(()) => break candidate,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        }
    };
    let prepared = prepare(&stage);
    if let Err(e) = prepared {
        fs::remove_dir_all(&stage).ok();
        return Err(e);
    }
    let mut backups = Vec::new();
    let mut installed = Vec::new();
    let committed = (|| -> Result<()> {
        for (index, output) in outputs.iter().enumerate() {
            if let Ok(metadata) = fs::symlink_metadata(output) {
                if metadata.is_symlink()
                    || metadata.is_file() != stage.join(output.file_name().unwrap()).is_file()
                {
                    return Err(AppError::Other(format!(
                        "Unexpected output type: {}",
                        output.display()
                    )));
                }
                if !force {
                    return Err(AppError::Other(format!(
                        "Output appeared during merge: {}",
                        output.display()
                    )));
                }
                let backup = stage.join(format!("backup-{index}"));
                fs::rename(output, &backup)?;
                backups.push((output, backup));
            }
            let source = stage.join(output.file_name().unwrap());
            if source.is_file() && !force {
                // Do not replace a file created while the merge was running.
                fs::hard_link(&source, output)?;
            } else {
                fs::rename(source, output)?;
            }
            installed.push(output);
        }
        Ok(())
    })();
    if let Err(error) = committed {
        let mut rollback_errors = Vec::new();
        for output in installed.into_iter().rev() {
            if let Err(e) = fs::rename(output, stage.join(output.file_name().unwrap())) {
                rollback_errors.push(e.to_string());
            }
        }
        for (output, backup) in backups.into_iter().rev() {
            if let Err(e) = fs::rename(backup, output) {
                rollback_errors.push(e.to_string());
            }
        }
        if !rollback_errors.is_empty() {
            return Err(AppError::Other(format!(
                "{error}; rollback failed: {}. Recovery files: {}",
                rollback_errors.join(", "),
                stage.display()
            )));
        }
        fs::remove_dir_all(&stage).ok();
        return Err(error);
    }
    fs::remove_dir_all(&stage).map_err(|e| {
        AppError::Other(format!(
            "merge succeeded but could not remove staging directory {}: {e}",
            stage.display()
        ))
    })?;
    Ok(())
}
