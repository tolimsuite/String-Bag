use crate::{Error, Result};

pub fn here() -> Result<(f64, f64)> {
    Err(Error::new("location is not available on this platform"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn location_degrades_with_an_explicit_error() {
        let error = here().unwrap_err();
        assert!(error.message().contains("location"));
    }
}
