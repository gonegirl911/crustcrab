use super::{WalkFilesError, walk_files};
use base::collections::indexmap::FxIndexMap;
use compact_str::{CompactString, ToCompactString};
use std::{
    ffi::OsStr,
    fs, io,
    path::{Component, Path, PathBuf},
};
use thiserror::Error;
use wesl::{
    Compiler, Resolver,
    resolver::VirtualResolver,
    syntax::{GlobalDeclaration, ModulePath, PathOrigin, TranslationUnit},
};

pub(crate) struct Library(FxIndexMap<ModulePath, CompiledModule>);

impl Library {
    pub(crate) fn load<R: AsRef<Path>>(root: R) -> Result<Self, Error> {
        let resolver = Self::load_resolver(root.as_ref())?;
        let candidates = resolver
            .modules()
            .filter(|(_, source)| Self::is_compilation_candidate(source))
            .map(|(module_path, _)| module_path);
        let compiler = Compiler::default().with_resolver(&resolver);
        Self::compile(&compiler, candidates)
    }

    #[track_caller]
    pub(crate) fn descriptor<P: AsRef<Path>>(&self, path: P) -> wgpu::ShaderModuleDescriptor<'_> {
        let path = path.as_ref();
        if path.extension().is_some() {
            panic!("path may not include an extension");
        }

        let module_path = match Self::parse_path(path) {
            Ok(v) => v,
            Err(e) => {
                panic!("parse {}: {e}", path.display());
            }
        };

        let Some(CompiledModule { label, source }) = self.0.get(&module_path) else {
            panic!("shader at {} not found", path.display());
        };

        wgpu::ShaderModuleDescriptor {
            label: Some(label),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        }
    }

    fn load_resolver(root: &Path) -> Result<VirtualResolver<'_>, Error> {
        let mut resolver = VirtualResolver::new();
        let files =
            walk_files(root, Self::is_recognized_extension).map_err(|e| Error::WalkFiles {
                root: root.to_owned(),
                source: e,
            })?;
        for file in files {
            let (full_path, path) = file?;

            let module_path = match Self::parse_path(&path) {
                Ok(v) => v,
                Err(e) => {
                    return Err(Error::ParsePath {
                        full_path,
                        source: e,
                    });
                }
            };
            if resolver.get_module(&module_path).is_ok() {
                return Err(Error::DuplicateModule(module_path));
            }

            let source = fs::read_to_string(&full_path).map_err(|e| Error::Read {
                full_path,
                source: e,
            })?;

            resolver.add_module(module_path, source.into());
        }
        Ok(resolver)
    }

    fn compile<'a>(
        compiler: &Compiler<impl Resolver>,
        candidates: impl IntoIterator<Item = &'a ModulePath>,
    ) -> Result<Self, Error> {
        let mut candidates = candidates
            .into_iter()
            .map(|module_path| (module_path.to_compact_string(), module_path))
            .collect::<Vec<_>>();
        candidates.sort_unstable_by(|(a, _), (b, _)| a.cmp(b));

        let modules = candidates
            .into_iter()
            .map(|(label, module_path)| {
                let res = compiler.compile_module(module_path)?;
                Ok((
                    module_path.clone(),
                    CompiledModule {
                        label,
                        source: res.to_string(),
                    },
                ))
            })
            .collect::<Result<_, wesl::Error>>()?;
        Ok(Self(modules))
    }

    fn parse_path(path: &Path) -> Result<ModulePath, ParsePathError> {
        let mut components = vec![];

        for component in path.with_extension("").components() {
            match component {
                Component::CurDir => {}
                Component::ParentDir if components.pop().is_some() => {}
                Component::Normal(name) => {
                    let name = name.to_str().ok_or(ParsePathError::NonUtf8)?;
                    components.push(name.to_owned());
                }
                _ => {
                    return Err(ParsePathError::EscapesPackageRoot);
                }
            }
        }

        if components.is_empty() {
            return Err(ParsePathError::Empty);
        }

        Ok(ModulePath::new(PathOrigin::Absolute, components))
    }

    fn is_recognized_extension(extension: &OsStr) -> bool {
        extension == "wesl" || extension == "wgsl"
    }

    fn is_compilation_candidate(source: &str) -> bool {
        let Ok(unit) = source.parse::<TranslationUnit>() else {
            return true;
        };
        unit.global_declarations.iter().any(|decl| {
            let GlobalDeclaration::Function(function) = decl.as_ref() else {
                return false;
            };
            function.attributes.iter().any(|a| a.is_entry_point())
        })
    }
}

struct CompiledModule {
    label: CompactString,
    source: String,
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
    #[error("parse path {}: {source}", full_path.display())]
    ParsePath {
        full_path: PathBuf,
        source: ParsePathError,
    },
    #[error("duplicate module `{0}`")]
    DuplicateModule(ModulePath),
    #[error("read {}: {source}", full_path.display())]
    Read {
        full_path: PathBuf,
        source: io::Error,
    },
    #[error(transparent)]
    Wesl(#[from] wesl::Error),
}

#[derive(Debug, Error)]
pub(crate) enum ParsePathError {
    #[error("path escapes package root")]
    EscapesPackageRoot,
    #[error("path is not valid UTF-8")]
    NonUtf8,
    #[error("path is empty")]
    Empty,
}
