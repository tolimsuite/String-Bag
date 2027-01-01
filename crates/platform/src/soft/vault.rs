use crate::util::data_dir;
use aes_gcm::aead::{rand_core::RngCore, Aead, OsRng};
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use std::io::{Error, ErrorKind, Result};
use std::path::Path;

const MARK: &[u8] = b"Smooth sealed 1\n";

fn key_file() -> Option<std::path::PathBuf> {
    let dir = data_dir();
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join("vault.key");
    if let Ok(bytes) = std::fs::read(&path) {
        if bytes.len() == 32 {
            return Some(path);
        }
    }
    let mut key = [0u8; 32];
    OsRng.fill_bytes(&mut key);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    match options.open(&path) {
        Ok(mut file) => {
            use std::io::Write;
            file.write_all(&key).ok()?;
            Some(path)
        }
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Some(path),
        Err(_) => None,
    }
}

fn load_key() -> Option<[u8; 32]> {
    let path = key_file()?;
    let bytes = std::fs::read(path).ok()?;
    bytes.try_into().ok()
}

fn crypt_with(key: [u8; 32], data: &[u8], seal: bool) -> Option<Vec<u8>> {
    let cipher = Aes256Gcm::new_from_slice(&key).ok()?;
    if seal {
        let mut nonce = [0u8; 12];
        OsRng.fill_bytes(&mut nonce);
        let encrypted = cipher.encrypt(Nonce::from_slice(&nonce), data).ok()?;
        let mut out = Vec::with_capacity(12 + encrypted.len());
        out.extend_from_slice(&nonce);
        out.extend_from_slice(&encrypted);
        Some(out)
    } else {
        if data.len() < 12 {
            return None;
        }
        let (nonce, body) = data.split_at(12);
        cipher.decrypt(Nonce::from_slice(nonce), body).ok()
    }
}

pub fn seal(plain: Vec<u8>) -> Vec<u8> {
    let sealed = std::env::var_os("SMOOTH_HOME").is_none().then(|| load_key().and_then(|key| crypt_with(key, &plain, true))).flatten();
    sealed.map_or(plain, |s| [MARK, &s].concat())
}

pub fn unseal(b: Vec<u8>) -> Result<Vec<u8>> {
    match b.strip_prefix(MARK) {
        Some(s) => load_key().and_then(|key| crypt_with(key, s, false)).ok_or_else(|| Error::new(ErrorKind::InvalidData, "the sealed data cannot be opened for this user")),
        None => Ok(b),
    }
}

pub fn read(path: impl AsRef<Path>) -> Result<Vec<u8>> {
    unseal(std::fs::read(path)?)
}

pub fn ours(path: &str) -> bool {
    Path::new(path).starts_with(data_dir().join("stash"))
}

pub fn lend(path: &str) {
    if ours(path) {
        if let Some(plain) = std::fs::read(path).ok().filter(|b| b.starts_with(MARK)).and_then(|b| unseal(b).ok()) {
            let _ = smooth_core::store::write_atomic(Path::new(path), &plain);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sealed_data_round_trips_and_rejects_tampering() {
        let key = [7u8; 32];
        let sealed = crypt_with(key, b"a secret", true).unwrap();
        assert!(!sealed.windows(6).any(|w| w == b"secret"));
        assert_eq!(crypt_with(key, &sealed, false).unwrap(), b"a secret");
        let mut broken = sealed.clone();
        broken[12] ^= 1;
        assert!(crypt_with(key, &broken, false).is_none());
        assert_eq!(unseal(b"plain".to_vec()).unwrap(), b"plain");
        assert!(unseal([MARK, b"short".as_slice()].concat()).is_err());
    }
}
