//! HRA (Hruit Resource Archive): a compact, versioned application package.
//! Encrypted archives use XChaCha20-Poly1305; no home-grown cryptography.

use chacha20poly1305::{
    aead::{Aead, KeyInit},
    Key, XChaCha20Poly1305, XNonce,
};
use std::path::{Component, Path, PathBuf};

const MAGIC: &[u8; 4] = b"HRA1";
const VERSION: u8 = 1;
const ENCRYPTED: u8 = 1;
const MAX_ENTRIES: u32 = 65_536;
const MAX_PATH: usize = 4096;
const MAX_ENTRY_BYTES: usize = 256 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HraEntry {
    pub path: PathBuf,
    pub bytes: Vec<u8>,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct HraOptions {
    pub encrypt: bool,
}
#[derive(Clone, Debug, Default)]
pub struct HraPackage {
    pub entries: Vec<HraEntry>,
}
#[derive(Debug)]
pub enum HraError {
    InvalidHeader,
    InvalidArchive(&'static str),
    InvalidPath,
    MissingKey,
    Crypto,
    Random(getrandom::Error),
    SizeLimit,
}
impl std::fmt::Display for HraError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidHeader => f.write_str("invalid HRA header"),
            Self::InvalidArchive(s) => write!(f, "invalid HRA archive: {s}"),
            Self::InvalidPath => {
                f.write_str("HRA path must be relative and cannot escape its root")
            }
            Self::MissingKey => f.write_str("encrypted HRA requires a 32-byte key"),
            Self::Crypto => f.write_str("HRA authentication/decryption failed"),
            Self::Random(e) => write!(f, "secure nonce generation failed: {e}"),
            Self::SizeLimit => f.write_str("HRA archive exceeds a safety limit"),
        }
    }
}
impl std::error::Error for HraError {}

impl HraPackage {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add(&mut self, path: impl AsRef<Path>, bytes: Vec<u8>) -> Result<(), HraError> {
        let path = validate_path(path.as_ref())?;
        if self.entries.len() >= MAX_ENTRIES as usize || bytes.len() > MAX_ENTRY_BYTES {
            return Err(HraError::SizeLimit);
        }
        self.entries.push(HraEntry { path, bytes });
        Ok(())
    }
    pub fn encode(&self, options: HraOptions, key: Option<&[u8; 32]>) -> Result<Vec<u8>, HraError> {
        if options.encrypt && key.is_none() {
            return Err(HraError::MissingKey);
        }
        let mut body = Vec::new();
        put_u32(&mut body, self.entries.len() as u32);
        for entry in &self.entries {
            let path = entry.path.to_string_lossy().replace('\\', "/");
            if path.len() > MAX_PATH {
                return Err(HraError::SizeLimit);
            }
            put_u16(&mut body, path.len() as u16);
            body.extend_from_slice(path.as_bytes());
            put_u64(&mut body, entry.bytes.len() as u64);
            body.extend_from_slice(&entry.bytes);
        }
        let mut out = MAGIC.to_vec();
        out.extend([VERSION, if options.encrypt { ENCRYPTED } else { 0 }]);
        let mut nonce = [0u8; 24];
        if options.encrypt {
            getrandom::getrandom(&mut nonce).map_err(HraError::Random)?;
        }
        out.extend_from_slice(&nonce);
        let payload = if let Some(key) = key.filter(|_| options.encrypt) {
            XChaCha20Poly1305::new(Key::from_slice(key))
                .encrypt(XNonce::from_slice(&nonce), body.as_ref())
                .map_err(|_| HraError::Crypto)?
        } else {
            body
        };
        put_u64(&mut out, payload.len() as u64);
        out.extend_from_slice(&payload);
        Ok(out)
    }
    pub fn decode(bytes: &[u8], key: Option<&[u8; 32]>) -> Result<Self, HraError> {
        if bytes.len() < 38 || &bytes[..4] != MAGIC || bytes[4] != VERSION {
            return Err(HraError::InvalidHeader);
        }
        let flags = bytes[5];
        if flags & !ENCRYPTED != 0 {
            return Err(HraError::InvalidHeader);
        }
        let nonce: [u8; 24] = bytes[6..30].try_into().unwrap();
        let length = usize::try_from(read_u64(&bytes[30..38])?).map_err(|_| HraError::SizeLimit)?;
        if length > bytes.len() - 38 {
            return Err(HraError::InvalidArchive("truncated payload"));
        }
        let payload = &bytes[38..38 + length];
        let body = if flags & ENCRYPTED != 0 {
            let key = key.ok_or(HraError::MissingKey)?;
            XChaCha20Poly1305::new(Key::from_slice(key))
                .decrypt(XNonce::from_slice(&nonce), payload)
                .map_err(|_| HraError::Crypto)?
        } else {
            payload.to_vec()
        };
        parse_body(&body)
    }
}
fn validate_path(path: &Path) -> Result<PathBuf, HraError> {
    if path.is_absolute()
        || path
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::Prefix(_)))
    {
        return Err(HraError::InvalidPath);
    }
    let path = path.to_owned();
    if path.as_os_str().is_empty() || path.to_string_lossy().len() > MAX_PATH {
        return Err(HraError::InvalidPath);
    }
    Ok(path)
}
fn parse_body(body: &[u8]) -> Result<HraPackage, HraError> {
    let mut cursor = 0;
    let count = take_u32(body, &mut cursor)?;
    if count > MAX_ENTRIES {
        return Err(HraError::SizeLimit);
    }
    let mut package = HraPackage::new();
    for _ in 0..count {
        let path_len = take_u16(body, &mut cursor)? as usize;
        if path_len == 0 || path_len > MAX_PATH {
            return Err(HraError::SizeLimit);
        }
        let path = String::from_utf8(take(body, &mut cursor, path_len)?.to_vec())
            .map_err(|_| HraError::InvalidPath)?;
        let size =
            usize::try_from(take_u64(body, &mut cursor)?).map_err(|_| HraError::SizeLimit)?;
        if size > MAX_ENTRY_BYTES {
            return Err(HraError::SizeLimit);
        }
        let data = take(body, &mut cursor, size)?.to_vec();
        package.add(path, data)?;
    }
    if cursor != body.len() {
        return Err(HraError::InvalidArchive("trailing bytes"));
    }
    Ok(package)
}
fn take<'a>(data: &'a [u8], cursor: &mut usize, size: usize) -> Result<&'a [u8], HraError> {
    let end = cursor.checked_add(size).ok_or(HraError::SizeLimit)?;
    if end > data.len() {
        return Err(HraError::InvalidArchive("truncated field"));
    }
    let value = &data[*cursor..end];
    *cursor = end;
    Ok(value)
}
fn put_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn put_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn put_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn read_u64(data: &[u8]) -> Result<u64, HraError> {
    Ok(u64::from_le_bytes(
        data.try_into().map_err(|_| HraError::InvalidHeader)?,
    ))
}
fn take_u16(data: &[u8], cursor: &mut usize) -> Result<u16, HraError> {
    Ok(u16::from_le_bytes(
        take(data, cursor, 2)?.try_into().unwrap(),
    ))
}
fn take_u32(data: &[u8], cursor: &mut usize) -> Result<u32, HraError> {
    Ok(u32::from_le_bytes(
        take(data, cursor, 4)?.try_into().unwrap(),
    ))
}
fn take_u64(data: &[u8], cursor: &mut usize) -> Result<u64, HraError> {
    Ok(u64::from_le_bytes(
        take(data, cursor, 8)?.try_into().unwrap(),
    ))
}
