//! Signed extension block of the hello and the hello acknowledgement (wire-format freeze).
//!
//! ```text
//! block = count u8 (0..=8), then `count` entries: type u16, len u16, value[len]
//! ```
//!
//! Entries appear in strictly increasing type order, so each set of extensions has exactly one encoding, and the
//! values add up to at most 1024 bytes. The block sits before the signature and is part of the signed input, so
//! it cannot be changed in transit. A type with the high bit set (`CRITICAL`) must be understood: a peer that does
//! not know it refuses the message. Other unknown types are ignored, but stay signed and in the transcript.
//! Protocol version 2 defines no extension types; the block exists so that later additions do not need a new
//! version.

use crate::codec::Reader;
use crate::error::{Error, Result};

/// Most entries in one block.
pub const MAX_EXTENSIONS: usize = 8;
/// Most value bytes in one block (all entries together).
pub const MAX_EXTENSION_BYTES: usize = 1024;
/// Type bit marking an extension the peer must understand.
pub const CRITICAL: u16 = 0x8000;
/// Extension types this build understands. None in protocol version 2.
pub const KNOWN: &[u16] = &[];
/// Largest encoded block.
pub const MAX_BLOCK_LEN: usize = 1 + MAX_EXTENSIONS * 4 + MAX_EXTENSION_BYTES;

/// A validated extension block.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Extensions(Vec<(u16, Vec<u8>)>);

impl Extensions {
    /// No extensions (all version 2 messages this build writes).
    pub fn none() -> Self {
        Self(Vec::new())
    }

    /// Build a block, checking count, total size and strictly increasing types.
    pub fn new(entries: Vec<(u16, Vec<u8>)>) -> Result<Self> {
        if entries.len() > MAX_EXTENSIONS {
            return Err(Error::Malformed("too many extensions"));
        }
        if entries.iter().map(|(_, v)| v.len()).sum::<usize>() > MAX_EXTENSION_BYTES {
            return Err(Error::Malformed("extensions too large"));
        }
        if entries.windows(2).any(|w| w[0].0 >= w[1].0) {
            return Err(Error::Malformed("extension types out of order"));
        }
        Ok(Self(entries))
    }

    /// The entries, in increasing type order.
    pub fn entries(&self) -> &[(u16, Vec<u8>)] {
        &self.0
    }

    /// Whether the block has no entries.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The encoded block, as it appears on the wire and in the signed input.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(1 + self.0.iter().map(|(_, x)| 4 + x.len()).sum::<usize>());
        v.push(self.0.len() as u8);
        for (t, x) in &self.0 {
            v.extend_from_slice(&t.to_be_bytes());
            v.extend_from_slice(&(x.len() as u16).to_be_bytes());
            v.extend_from_slice(x);
        }
        v
    }

    /// Read a block. Every bound is checked before the value is copied.
    pub fn decode(r: &mut Reader<'_>) -> Result<Self> {
        let n = r.u8()? as usize;
        if n > MAX_EXTENSIONS {
            return Err(Error::Malformed("too many extensions"));
        }
        let mut entries = Vec::with_capacity(n);
        let mut total = 0usize;
        for _ in 0..n {
            let t = u16::from_be_bytes(r.array()?);
            let len = u16::from_be_bytes(r.array()?) as usize;
            total += len;
            if total > MAX_EXTENSION_BYTES {
                return Err(Error::Malformed("extensions too large"));
            }
            entries.push((t, r.raw(len)?.to_vec()));
        }
        Self::new(entries)
    }

    /// The first critical type in the block that is not in `known`, if any.
    pub fn unknown_critical(&self, known: &[u16]) -> Option<u16> {
        self.0.iter().map(|(t, _)| *t).find(|t| t & CRITICAL != 0 && !known.contains(t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rt(e: &Extensions) -> Result<Extensions> {
        let b = e.to_bytes();
        let mut r = Reader::new(&b);
        let d = Extensions::decode(&mut r)?;
        r.finish()?;
        Ok(d)
    }

    #[test]
    fn empty_block_is_one_zero_byte() {
        assert_eq!(Extensions::none().to_bytes(), vec![0]);
        assert_eq!(rt(&Extensions::none()).unwrap(), Extensions::none());
    }

    #[test]
    fn round_trip_and_bounds() {
        let e = Extensions::new(vec![(1, vec![1, 2]), (0x8001, vec![]), (0xffff, vec![9; 1022])]).unwrap();
        assert_eq!(rt(&e).unwrap(), e);
        assert!(Extensions::new(vec![(1, vec![]); 2]).is_err());
        assert!(Extensions::new(vec![(2, vec![]), (1, vec![])]).is_err());
        assert!(Extensions::new((0..9).map(|t| (t, vec![])).collect()).is_err());
        assert!(Extensions::new(vec![(1, vec![0; 1025])]).is_err());
    }

    #[test]
    fn decode_rejects_hostile_blocks() {
        for bad in [
            vec![9u8],                       // count above the maximum
            vec![1, 0, 1, 0, 5, 1, 2],       // value shorter than its length
            vec![2, 0, 2, 0, 0, 0, 1, 0, 0], // types out of order
            vec![1, 0, 1, 0x04, 0x01],       // 1025 bytes declared
        ] {
            let mut r = Reader::new(&bad);
            assert!(Extensions::decode(&mut r).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn critical_unknown_types_are_reported() {
        let e = Extensions::new(vec![(7, vec![]), (0x8002, vec![])]).unwrap();
        assert_eq!(e.unknown_critical(KNOWN), Some(0x8002));
        assert_eq!(e.unknown_critical(&[0x8002]), None);
        assert_eq!(Extensions::new(vec![(7, vec![])]).unwrap().unknown_critical(KNOWN), None);
    }
}
