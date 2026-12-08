pub(crate) use image::*;

use super::{WalkFilesError, walk_files};
use crate::renderer::texture::{self, image::ImageTextureData};
use base::collections::indexmap::FxIndexMap;
use std::{
    ffi::OsStr,
    marker::PhantomData,
    ops::{Deref, Index},
    path::{Path, PathBuf},
};
use thiserror::Error;

pub(crate) struct Library(FxIndexMap<PathBuf, RgbaImage>);

impl Library {
    pub(crate) fn load<R: AsRef<Path>>(root: R) -> Result<Self, Error> {
        let root = root.as_ref();
        let mut images = FxIndexMap::default();
        let files =
            walk_files(root, Self::is_recognized_extension).map_err(|e| Error::WalkFiles {
                root: root.to_owned(),
                source: e,
            })?;
        for file in files {
            let (full_path, path) = file?;
            let image = open(&full_path).map_err(|source| Error::Open { full_path, source })?;
            images.insert(path, image.into_rgba8());
        }
        Ok(Self(images))
    }

    fn is_recognized_extension(extension: &OsStr) -> bool {
        extension == "png"
    }
}

impl<P: AsRef<Path>> Index<P> for Library {
    type Output = RgbaImage;

    fn index(&self, path: P) -> &Self::Output {
        &self.0[path.as_ref()]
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
    #[error("open {}: {source}", full_path.display())]
    Open {
        full_path: PathBuf,
        source: ImageError,
    },
}

impl<'a, P, Container> From<&'a ImageBuffer<P, Container>> for ImageTextureData<P, &'a Container>
where
    P: Pixel,
    Container: Deref<Target = [P::Subpixel]>,
{
    fn from(buf: &'a ImageBuffer<P, Container>) -> Self {
        Self {
            width: buf.width(),
            height: buf.height(),
            container: buf.as_raw(),
            phantom: PhantomData,
        }
    }
}

macro_rules! impl_blocks {
    ($($ty:ty => $format:ident, $component:ty);* $(;)?) => {
        $(
            impl texture::Block for $ty {
                type Component = $component;
                type Repr = Self;

                const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::$format;
            }
        )*
    };
}

impl_blocks! {
    Rgba<u8> => Rgba8Unorm, u8;
}
