//! Payload length padding (issue #23).
//!
//! The payload plaintext that goes into the AEAD is framed as
//!
//! ```text
//! inner = data || 0x01 || 0x00 * n
//! ```
//!
//! The same layout as the TLS 1.3 inner plaintext (RFC 8446, section 5.4), with a fixed marker byte instead of a
//! content type. Every payload carries the marker, padded or not, so the receiver never needs to know the sender's
//! padding policy: it strips trailing zeros and requires the marker. With padding on, the sender picks `n` so that
//! `data.len() + n` is the smallest configured bucket that fits, or `MAX_PAYLOAD_BYTES` above the largest bucket.
//! An observer then learns the bucket, not the exact length. The padding is inside the encryption and authenticated.

use crate::error::{Error, Result};
use crate::limits::MAX_PAYLOAD_BYTES;

/// Marker byte that ends the data inside the payload plaintext.
pub const MARKER: u8 = 0x01;

/// Most buckets a policy may list.
pub const MAX_BUCKETS: usize = 16;

/// Smallest bucket a policy may list.
pub const MIN_BUCKET: u32 = 16;

/// Default buckets (powers of four from 256 B). Above the largest, payloads are padded to `MAX_PAYLOAD_BYTES`.
pub const DEFAULT_BUCKETS: [u32; 5] = [256, 1024, 4096, 16 * 1024, 64 * 1024];

/// Padded data length for `len` bytes of data: the smallest bucket `>= len`, else `MAX_PAYLOAD_BYTES`.
/// `buckets` must be strictly increasing (the policy validates this). Never returns less than `len`.
pub fn target_len(len: usize, buckets: &[u32]) -> usize {
    buckets.iter().map(|&b| b as usize).find(|&b| b >= len).unwrap_or(MAX_PAYLOAD_BYTES).max(len)
}

/// Build the payload plaintext: `data`, the marker, then zeros up to `padded_len` (data plus padding).
/// `padded_len` below `data.len()` means no padding.
pub fn frame(data: &[u8], padded_len: usize) -> Vec<u8> {
    let total = padded_len.max(data.len()) + 1;
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(data);
    out.push(MARKER);
    out.resize(total, 0);
    out
}

/// Recover the data from a payload plaintext. Fails if the plaintext has no marker after its trailing zeros.
pub fn unframe(inner: &[u8]) -> Result<&[u8]> {
    let end = inner.iter().rposition(|&b| b != 0).ok_or(Error::Malformed("payload plaintext has no marker"))?;
    if inner[end] != MARKER {
        return Err(Error::Malformed("payload plaintext has no marker"));
    }
    Ok(&inner[..end])
}

/// Check a bucket list: at most `MAX_BUCKETS`, strictly increasing, each within `MIN_BUCKET..=MAX_PAYLOAD_BYTES`.
pub fn validate_buckets(buckets: &[u32]) -> std::result::Result<(), &'static str> {
    if buckets.is_empty() || buckets.len() > MAX_BUCKETS {
        return Err("padding.buckets must list 1 to 16 sizes");
    }
    if buckets.iter().any(|&b| b < MIN_BUCKET || b as usize > MAX_PAYLOAD_BYTES) {
        return Err("padding.buckets sizes must be 16..=262144");
    }
    if buckets.windows(2).any(|w| w[0] >= w[1]) {
        return Err("padding.buckets must be strictly increasing");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_and_unframe_round_trip() {
        for data in [&b""[..], b"a", b"\x00\x00", b"x\x01", &[0u8; 300]] {
            for pad in [0, data.len(), 256, 1024] {
                let f = frame(data, pad);
                assert_eq!(f.len(), pad.max(data.len()) + 1);
                assert_eq!(unframe(&f).unwrap(), data);
            }
        }
    }

    #[test]
    fn unframe_rejects_missing_marker() {
        assert!(unframe(&[]).is_err());
        assert!(unframe(&[0, 0, 0]).is_err());
        assert!(unframe(b"abc").is_err());
        assert!(unframe(&[b'a', 2, 0]).is_err());
    }

    #[test]
    fn target_picks_smallest_fitting_bucket() {
        let b = DEFAULT_BUCKETS;
        assert_eq!(target_len(0, &b), 256);
        assert_eq!(target_len(256, &b), 256);
        assert_eq!(target_len(257, &b), 1024);
        assert_eq!(target_len(65536, &b), 65536);
        assert_eq!(target_len(65537, &b), MAX_PAYLOAD_BYTES);
        assert_eq!(target_len(MAX_PAYLOAD_BYTES, &b), MAX_PAYLOAD_BYTES);
    }

    #[test]
    fn bucket_lists_are_bounded() {
        assert!(validate_buckets(&DEFAULT_BUCKETS).is_ok());
        assert!(validate_buckets(&[]).is_err());
        assert!(validate_buckets(&[15]).is_err());
        assert!(validate_buckets(&[MAX_PAYLOAD_BYTES as u32 + 1]).is_err());
        assert!(validate_buckets(&[256, 256]).is_err());
        assert!(validate_buckets(&[1024, 256]).is_err());
        assert!(validate_buckets(&(1..=17).map(|i| i * 16).collect::<Vec<_>>()).is_err());
    }
}
