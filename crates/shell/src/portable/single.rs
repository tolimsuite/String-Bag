use smooth_platform as os;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};

const LOCK_EX: i32 = 2;
const LOCK_NB: i32 = 4;

unsafe extern "C" {
    fn flock(fd: i32, operation: i32) -> i32;
}

#[derive(Debug)]
pub enum LockError {
    AlreadyRunning,
    Io(io::Error),
}

impl fmt::Display for LockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyRunning => write!(f, "another copy is already running"),
            Self::Io(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for LockError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::AlreadyRunning => None,
            Self::Io(e) => Some(e),
        }
    }
}

#[derive(Debug)]
pub struct SingleInstance {
    // Closing the descriptor releases the lock; the file stays so another process never locks a removed inode.
    _file: File,
}

pub fn lock_path() -> PathBuf {
    os::util::data_dir().join("instance.lock")
}

impl SingleInstance {
    pub fn acquire() -> Result<Self, LockError> {
        let path = lock_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(LockError::Io)?;
        }
        Self::try_acquire_at(&path)
    }

    pub fn try_acquire_at(path: &Path) -> Result<Self, LockError> {
        let file = OpenOptions::new().create(true).truncate(false).read(true).write(true).open(path).map_err(LockError::Io)?;
        loop {
            // SAFETY: flock operates on the open descriptor owned by file.
            let result = unsafe { flock(file.as_raw_fd(), LOCK_EX | LOCK_NB) };
            if result == 0 {
                return Ok(Self { _file: file });
            }
            let err = io::Error::last_os_error();
            match err.kind() {
                io::ErrorKind::WouldBlock => return Err(LockError::AlreadyRunning),
                io::ErrorKind::Interrupted => continue,
                _ => return Err(LockError::Io(err)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let dir = std::env::temp_dir().join(format!("string-bag-single-{}-{name}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn lock(&self) -> PathBuf {
            self.0.join("instance.lock")
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn second_acquisition_fails_until_first_is_released() {
        let dir = TempDir::new("contend");
        let path = dir.lock();
        let first = SingleInstance::try_acquire_at(&path).expect("first lock");
        assert!(matches!(SingleInstance::try_acquire_at(&path), Err(LockError::AlreadyRunning)));
        drop(first);
        assert!(SingleInstance::try_acquire_at(&path).is_ok());
    }

    #[test]
    fn acquisition_creates_missing_lock_file() {
        let dir = TempDir::new("create");
        let path = dir.0.join("nested").join("instance.lock");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let guard = SingleInstance::try_acquire_at(&path).expect("lock");
        assert!(path.exists());
        drop(guard);
        assert!(path.exists());
    }

    #[test]
    fn independent_lock_files_do_not_contend() {
        let first_dir = TempDir::new("independent-a");
        let second_dir = TempDir::new("independent-b");
        let first = SingleInstance::try_acquire_at(&first_dir.lock()).expect("first lock");
        let second = SingleInstance::try_acquire_at(&second_dir.lock()).expect("second lock");
        assert!(matches!(SingleInstance::try_acquire_at(&first_dir.lock()), Err(LockError::AlreadyRunning)));
        drop((first, second));
    }
}
