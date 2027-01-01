use std::ffi::CStr;
use std::path::Path;

pub struct Db {
    _private: (),
}

impl Db {
    pub fn open(_path: &Path) -> Option<Db> {
        None
    }

    pub fn rows(&self, _sql: &CStr, _arg: i64) -> Option<Vec<Vec<String>>> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_a_notification_database_is_unavailable() {
        assert!(Db::open(Path::new("/nonexistent/notificationcenter.db")).is_none());
    }
}
