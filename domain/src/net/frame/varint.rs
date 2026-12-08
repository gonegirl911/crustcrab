use std::{
    io::{self, Read},
    slice,
};
use thiserror::Error;

pub(super) fn encode(mut n: u64, buf: &mut [u8; max_len(u64::MAX)]) -> usize {
    let mut i = 0;
    loop {
        buf[i] = n as u8 & PAYLOAD_MASK;

        n >>= PAYLOAD_BITS_PER_BYTE;
        if n == 0 {
            break i + 1;
        }

        buf[i] |= CONTINUATION_MASK;
        i += 1;
    }
}

pub(super) fn read<R: Read + ?Sized>(src: &mut R, max_n: u64) -> Result<u64, ReadError> {
    assert!(max_n < 1u64 << 63);

    let mut n = 0;
    let mut i = 0;
    let mut byte = 0;

    loop {
        src.read_exact(slice::from_mut(&mut byte))?;
        if i == max_len(max_n) - 1 && byte & CONTINUATION_MASK != 0 {
            break Err(ReadError::Overflow);
        }

        let bits = byte & PAYLOAD_MASK;
        n |= (bits as u64) << (i * PAYLOAD_BITS_PER_BYTE);
        if n > max_n {
            break Err(ReadError::Overflow);
        }

        if byte & CONTINUATION_MASK == 0 {
            break Ok(n);
        }

        i += 1;
    }
}

#[derive(Debug, Error)]
pub(super) enum ReadError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("varint overflow")]
    Overflow,
}

const fn max_len(max_n: u64) -> usize {
    let bits = u64::BITS - max_n.leading_zeros();
    if bits == 0 {
        1
    } else {
        (bits as usize).div_ceil(PAYLOAD_BITS_PER_BYTE)
    }
}

const PAYLOAD_BITS_PER_BYTE: usize = 7;
const PAYLOAD_MASK: u8 = (1 << PAYLOAD_BITS_PER_BYTE) - 1;
const CONTINUATION_MASK: u8 = 1 << PAYLOAD_BITS_PER_BYTE;
