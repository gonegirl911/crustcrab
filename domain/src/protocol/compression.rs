use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{self, DeserializeOwned},
};
use std::{
    cell::RefCell,
    io, mem,
    sync::{Arc, OnceLock},
};
use thiserror::Error;
use zstd::{
    bulk::{Compressor, Decompressor},
    zstd_safe::{self, ContentSizeError},
};

pub struct Compressed<T> {
    pub mut(self) inner: T,
    wire: Arc<OnceLock<Box<[u8]>>>,
}

impl<T: Serialize> Serialize for Compressed<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let wire = self.wire.get_or_init(|| {
            RAW_SCRATCH
                .with_borrow_mut(|buf| {
                    buf.clear();
                    *buf = postcard::to_extend(&self.inner, mem::take(buf)).unwrap();
                    COMPRESSOR.with_borrow_mut(|ctx| compress(ctx, buf))
                })
                .into()
        });
        serializer.serialize_bytes(wire)
    }
}

impl<'de, T: DeserializeOwned> Deserialize<'de> for Compressed<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = Deserialize::deserialize(deserializer)?;
        let raw = DECOMPRESSOR
            .with_borrow_mut(|ctx| decompress(ctx, wire))
            .map_err(de::Error::custom)?;
        Ok(Self {
            inner: postcard::from_bytes(&raw).map_err(de::Error::custom)?,
            wire: Default::default(),
        })
    }
}

fn compress(ctx: &mut Compressor, raw: &[u8]) -> Vec<u8> {
    assert!(raw.len() as u64 <= MAX_CONTENT_LEN);
    ctx.compress(raw).unwrap()
}

fn decompress(ctx: &mut Decompressor, wire: &[u8]) -> Result<Vec<u8>, Error> {
    let len = zstd_safe::get_frame_content_size(wire)
        .map_err(Error::ContentSize)?
        .ok_or(Error::MissingContentSize)?;

    if len > MAX_CONTENT_LEN {
        return Err(Error::ExcessiveContentSize);
    }

    Ok(ctx.decompress(wire, len as usize)?)
}

#[derive(Debug, Error)]
enum Error {
    #[error("get zstd frame content size: {0}")]
    ContentSize(ContentSizeError),
    #[error("missing zstd frame content size")]
    MissingContentSize,
    #[error("excessive zstd frame content size")]
    ExcessiveContentSize,
    #[error(transparent)]
    Io(#[from] io::Error),
}

thread_local! {
    static COMPRESSOR: RefCell<Compressor<'static>> = Compressor::new(1).unwrap().into();
    static DECOMPRESSOR: RefCell<Decompressor<'static>> = Decompressor::new().unwrap().into();
    static RAW_SCRATCH: RefCell<Vec<u8>> = const { RefCell::new(vec![]) };
}

const MAX_CONTENT_LEN: u64 = 256 * 1024;
