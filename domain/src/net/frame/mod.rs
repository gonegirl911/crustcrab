mod varint;

use serde::{Deserialize, Serialize};
use std::{
    io::{self, IoSlice, Read, Write},
    mem, slice,
};
use thiserror::Error;

pub fn write<T, W>(dst: &mut W, t: &T, buf: &mut Vec<u8>) -> Result<(), Error>
where
    T: Serialize + ?Sized,
    W: Write + ?Sized,
{
    buf.clear();
    *buf = postcard::to_extend(t, mem::take(buf)).unwrap();

    let len = buf.len();
    assert!(len <= MAX_FRAME_LEN);
    let mut varint_len_buf = [0; _];
    let varint_len_len = varint::encode(len as u64, &mut varint_len_buf);

    dst.write_all_vectored(&mut [
        IoSlice::new(&varint_len_buf[..varint_len_len]),
        IoSlice::new(buf),
    ])?;
    dst.flush()?;
    Ok(())
}

pub fn read<'a, T, R>(src: &mut R, buf: &'a mut Vec<u8>) -> Result<T, Error>
where
    T: Deserialize<'a>,
    R: Read + ?Sized,
{
    let mut first = 0;
    if probe(src, &mut first)? == 0 {
        return Err(Error::ConnectionClosed);
    }

    let mut src = slice::from_ref(&first).chain(src);

    let len = varint::read(&mut src, MAX_FRAME_LEN as u64)? as usize;

    buf.clear();
    buf.reserve(len);
    let read = src.take(len as u64).read_to_end(buf)?;
    if read != len {
        return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
    }

    Ok(postcard::from_bytes(buf)?)
}

fn probe<R: Read + ?Sized>(src: &mut R, byte: &mut u8) -> io::Result<usize> {
    loop {
        match src.read(slice::from_mut(byte)) {
            Ok(n) => {
                break Ok(n);
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => {
                break Err(e);
            }
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("connection closed at frame boundary")]
    ConnectionClosed,
    #[error("excessive frame length")]
    ExcessiveLength,
    #[error(transparent)]
    Postcard(#[from] postcard::Error),
}

impl From<varint::ReadError> for Error {
    fn from(error: varint::ReadError) -> Self {
        match error {
            varint::ReadError::Io(e) => Self::Io(e),
            varint::ReadError::Overflow => Self::ExcessiveLength,
        }
    }
}

const MAX_FRAME_LEN: usize = 1024 * 1024;
