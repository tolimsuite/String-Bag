use std::io::{Read, Write};

use flate2::Compression as FlateLevel;
use flate2::read::{DeflateDecoder, GzDecoder};
use flate2::write::{DeflateEncoder, GzEncoder};
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Compression {
    Gzip,
    Deflate,
}

impl Compression {
    pub fn as_str(self) -> &'static str {
        match self {
            Compression::Gzip => "gzip",
            Compression::Deflate => "deflate",
        }
    }

    pub fn from_content_encoding(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "gzip" | "x-gzip" => Some(Compression::Gzip),
            "deflate" => Some(Compression::Deflate),
            _ => None,
        }
    }

    pub fn accept_encoding_value() -> &'static str {
        "gzip, deflate"
    }
}

pub fn compress(data: &[u8], algo: Compression, level: u32) -> Result<Vec<u8>> {
    let level = FlateLevel::new(level.min(9));
    let out = match algo {
        Compression::Gzip => {
            let mut encoder = GzEncoder::new(Vec::new(), level);
            encoder
                .write_all(data)
                .map_err(|e| Error::Compression(format!("gzip 压缩失败: {e}")))?;
            encoder
                .finish()
                .map_err(|e| Error::Compression(format!("gzip 压缩收尾失败: {e}")))?
        }
        Compression::Deflate => {
            let mut encoder = DeflateEncoder::new(Vec::new(), level);
            encoder
                .write_all(data)
                .map_err(|e| Error::Compression(format!("deflate 压缩失败: {e}")))?;
            encoder
                .finish()
                .map_err(|e| Error::Compression(format!("deflate 压缩收尾失败: {e}")))?
        }
    };
    Ok(out)
}

pub fn decompress(data: &[u8], algo: Compression) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    match algo {
        Compression::Gzip => {
            let mut decoder = GzDecoder::new(data);
            decoder
                .read_to_end(&mut out)
                .map_err(|e| Error::Compression(format!("gzip 解压失败: {e}")))?;
        }
        Compression::Deflate => {
            let mut decoder = DeflateDecoder::new(data);
            decoder
                .read_to_end(&mut out)
                .map_err(|e| Error::Compression(format!("deflate 解压失败: {e}")))?;
        }
    }
    Ok(out)
}

pub fn compress_if_smaller(
    data: &[u8],
    algo: Compression,
    level: u32,
    min_size: usize,
) -> Result<Option<Vec<u8>>> {
    if data.len() < min_size {
        return Ok(None);
    }
    let compressed = compress(data, algo, level)?;
    if compressed.len() < data.len() {
        Ok(Some(compressed))
    } else {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gzip_roundtrip() {
        let data = b"hello hive + connectx ".repeat(200);
        let compressed = compress(&data, Compression::Gzip, 6).unwrap();
        assert!(compressed.len() < data.len());
        assert_eq!(decompress(&compressed, Compression::Gzip).unwrap(), data);
    }

    #[test]
    fn deflate_roundtrip() {
        let data = b"abcdef0123456789".repeat(100);
        let compressed = compress(&data, Compression::Deflate, 6).unwrap();
        assert!(compressed.len() < data.len());
        assert_eq!(decompress(&compressed, Compression::Deflate).unwrap(), data);
    }

    #[test]
    fn compress_if_smaller_skips_small_or_incompressible() {
        let small = b"short";
        assert!(
            compress_if_smaller(small, Compression::Gzip, 6, 100)
                .unwrap()
                .is_none()
        );

        let mut state = 0x1234_5678_9abc_def0u64;
        let random: Vec<u8> = (0..4096)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state & 0xff) as u8
            })
            .collect();
        let result = compress_if_smaller(&random, Compression::Gzip, 6, 100).unwrap();

        if let Some(c) = result {
            assert!(c.len() < random.len());
        }

        let repetitive = b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".repeat(50);
        let out = compress_if_smaller(&repetitive, Compression::Gzip, 6, 100)
            .unwrap()
            .expect("重复数据应可压缩");
        assert_eq!(decompress(&out, Compression::Gzip).unwrap(), repetitive);
    }

    #[test]
    fn decodes_http_content_encoding_names() {
        assert_eq!(
            Compression::from_content_encoding("GZIP"),
            Some(Compression::Gzip)
        );
        assert_eq!(
            Compression::from_content_encoding("x-gzip"),
            Some(Compression::Gzip)
        );
        assert_eq!(
            Compression::from_content_encoding(" deflate "),
            Some(Compression::Deflate)
        );
        assert_eq!(Compression::from_content_encoding("br"), None);
        assert_eq!(Compression::Gzip.as_str(), "gzip");
    }

    #[test]
    fn corrupt_data_returns_error() {
        let err = decompress(b"not gzip at all", Compression::Gzip).unwrap_err();
        assert!(matches!(err, Error::Compression(_)));
    }
}
