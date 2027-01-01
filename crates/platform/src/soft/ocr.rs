use crate::{Error, Result};

pub fn ready() -> bool {
    false
}

pub fn read(_path: &str) -> Result<Vec<String>> {
    Err(Error::new("OCR is not available on this platform"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ocr_degrades_with_an_explicit_error() {
        assert!(!ready());
        let error = read("missing.png").unwrap_err();
        assert!(error.message().contains("OCR"));
    }
}
