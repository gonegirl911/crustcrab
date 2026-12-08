mod config;
pub(super) mod image;
mod shader;

use std::{
    ffi::OsStr,
    io,
    path::{Path, PathBuf},
};
use thiserror::Error;
use walkdir::{DirEntry, WalkDir};

fn walk_files(
    root: &Path,
    mut is_recognized_extension: impl FnMut(&OsStr) -> bool,
) -> Result<impl Iterator<Item = Result<(PathBuf, PathBuf), walkdir::Error>>, WalkFilesError> {
    fn is_hidden(entry: &DirEntry) -> bool {
        entry.file_name().as_encoded_bytes().starts_with(b".")
    }

    let metadata = root
        .metadata()
        .map_err(|e| WalkFilesError::RootMetadata { source: e })?;
    if !metadata.is_dir() {
        return Err(WalkFilesError::NonDirectoryRoot);
    }

    Ok(WalkDir::new(root)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|entry| entry.depth() == 0 || !is_hidden(entry))
        .filter_map(move |entry| {
            let entry = match entry {
                Ok(v) => v,
                Err(e) => {
                    return Some(Err(e));
                }
            };
            if !entry.file_type().is_file() {
                return None;
            }

            let full_path = entry.path();
            if !full_path
                .extension()
                .is_some_and(&mut is_recognized_extension)
            {
                return None;
            }

            let path = entry.path().strip_prefix(root).unwrap().to_owned();

            Some(Ok((entry.into_path(), path)))
        }))
}

#[derive(Debug, Error)]
pub(crate) enum WalkFilesError {
    #[error("query root metadata: {source}")]
    RootMetadata { source: io::Error },
    #[error("root must be a directory")]
    NonDirectoryRoot,
}
