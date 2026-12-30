use std::fs;
use std::io::Write;
use std::path::Path;

use uuid::Uuid;

use crate::error::EndpointError;

pub(crate) fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), EndpointError> {
    let parent = path.parent().ok_or_else(|| {
        EndpointError::Storage(format!("path has no parent directory: {}", path.display()))
    })?;
    fs::create_dir_all(parent).map_err(|error| {
        EndpointError::Storage(format!("create directory {}: {error}", parent.display()))
    })?;
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| {
            EndpointError::Storage(format!("path has no file name: {}", path.display()))
        })?;
    let temporary = parent.join(format!(".{file_name}.tmp-{}", Uuid::new_v4().simple()));
    if let Err(error) = write_file(&temporary, bytes) {
        let _ = fs::remove_file(&temporary);
        return Err(EndpointError::Storage(format!(
            "write temporary file {}: {error}",
            temporary.display()
        )));
    }
    if let Err(error) = replace_file(&temporary, path) {
        let _ = fs::remove_file(&temporary);
        return Err(EndpointError::Storage(format!(
            "replace file {}: {error}",
            path.display()
        )));
    }
    Ok(())
}

fn write_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = fs::File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(not(windows))]
fn replace_file(temporary: &Path, destination: &Path) -> std::io::Result<()> {
    fs::rename(temporary, destination)
}

#[cfg(windows)]
fn replace_file(temporary: &Path, destination: &Path) -> std::io::Result<()> {
    match fs::rename(temporary, destination) {
        Ok(()) => Ok(()),
        Err(error) => {
            if destination.exists() {
                fs::remove_file(destination)?;
                fs::rename(temporary, destination)
            } else {
                Err(error)
            }
        }
    }
}

pub(crate) fn truncate_text(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}
