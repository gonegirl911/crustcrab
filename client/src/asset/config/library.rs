use crate::asset::{WalkFilesError, walk_files};
use base::collections::indexmap::{FxIndexMap, map::Iter};
use std::{
    ffi::OsStr,
    fs, io,
    ops::Index,
    path::{Path, PathBuf},
};
use thiserror::Error;
use toml::{Table, de};

pub(crate) struct Library(FxIndexMap<PathBuf, Table>);

impl Library {
    pub(crate) fn load<R: AsRef<Path>>(root: R) -> Result<Self, Error> {
        let root = root.as_ref();
        let mut tables = FxIndexMap::default();
        let files =
            walk_files(root, Self::is_recognized_extension).map_err(|e| Error::WalkFiles {
                root: root.to_owned(),
                source: e,
            })?;
        for file in files {
            let (full_path, path) = file?;
            let contents = match fs::read_to_string(&full_path) {
                Ok(v) => v,
                Err(e) => {
                    return Err(Error::Read {
                        full_path,
                        source: e,
                    });
                }
            };
            let table = contents.parse().map_err(|e| Error::De {
                full_path,
                source: e,
            })?;
            tables.insert(path, table);
        }
        Ok(Library(tables))
    }

    pub(crate) fn iter(&self) -> Iter<'_, PathBuf, Table> {
        self.0.iter()
    }

    fn is_recognized_extension(extension: &OsStr) -> bool {
        extension == "toml"
    }
}

impl<P: AsRef<Path>> Index<P> for Library {
    type Output = Table;

    fn index(&self, path: P) -> &Self::Output {
        &self.0[path.as_ref()]
    }
}

impl<'a> IntoIterator for &'a Library {
    type Item = (&'a PathBuf, &'a Table);
    type IntoIter = Iter<'a, PathBuf, Table>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[derive(Debug, Error)]
pub(crate) enum Error {
    #[error("walk files in {root}: {source}")]
    WalkFiles {
        root: PathBuf,
        source: WalkFilesError,
    },
    #[error(transparent)]
    WalkDir(#[from] walkdir::Error),
    #[error("read {}: {source}", full_path.display())]
    Read {
        full_path: PathBuf,
        source: io::Error,
    },
    #[error("deserialize {}: {source}", full_path.display())]
    De {
        full_path: PathBuf,
        source: de::Error,
    },
}
