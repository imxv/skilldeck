use std::path::{Path, PathBuf};
use crate::errors::{Result, SkillDeckError};

#[cfg(unix)]
fn create_symlink(source: &Path, dest: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(source, dest)
}

#[cfg(windows)]
fn create_symlink(source: &Path, dest: &Path) -> std::io::Result<()> {
    std::os::windows::fs::symlink_file(source, dest)
}

#[cfg(not(any(unix, windows)))]
fn create_symlink(_source: &Path, _dest: &Path) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Other,
        "symlinks not supported",
    ))
}

fn resolve_link_target(path: &Path) -> std::io::Result<PathBuf> {
    let target = std::fs::read_link(path)?;
    if target.is_absolute() {
        return Ok(target);
    }
    let base = path
        .parent()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::Other, "missing parent dir"))?;
    Ok(base.join(target))
}

pub fn is_owned_symlink(path: &Path) -> Result<bool> {
    let meta = match std::fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e.into()),
    };

    if !meta.file_type().is_symlink() {
        return Ok(false);
    }

    let target = resolve_link_target(path)?;
    let skills_dir = crate::fs::paths::skills_dir()?;
    let skills_dir = std::fs::canonicalize(&skills_dir).unwrap_or(skills_dir);
    let target = std::fs::canonicalize(&target).unwrap_or_default();

    Ok(!target.as_os_str().is_empty() && target.starts_with(&skills_dir))
}

pub fn ensure_symlink(source: &Path, dest: &Path) -> Result<()> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }

    if dest.exists() {
        let meta = std::fs::symlink_metadata(dest)?;
        if meta.file_type().is_symlink() {
            let current = resolve_link_target(dest).unwrap_or_default();
            if !current.as_os_str().is_empty() && current == source {
                return Ok(());
            }
            if is_owned_symlink(dest)? {
                std::fs::remove_file(dest)?;
            } else {
                return Err(SkillDeckError::SymlinkConflict { path: dest.to_path_buf() });
            }
        } else {
            return Err(SkillDeckError::SymlinkConflict { path: dest.to_path_buf() });
        }
    }

    create_symlink(source, dest).map_err(|e| {
        if e.kind() == std::io::ErrorKind::Other {
            SkillDeckError::PlatformUnavailable { platform: "symlink".to_string() }
        } else {
            SkillDeckError::IoError(e)
        }
    })
}

pub fn remove_owned_symlink(path: &Path) -> Result<()> {
    if is_owned_symlink(path)? {
        std::fs::remove_file(path)?;
    }
    Ok(())
}
