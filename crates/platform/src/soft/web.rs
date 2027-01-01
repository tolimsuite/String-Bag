use crate::{Error, Result};
use std::io::Read;
use std::process::{Command, Stdio};

const LIMIT: usize = 8 << 20;

fn valid_url(url: &str) -> bool {
    (url.starts_with("https://") || url.starts_with("http://")) && !url.chars().any(|c| c.is_control() || c.is_whitespace())
}

pub fn get(url: &str) -> Result<String> {
    get_up_to(url, LIMIT)
}

pub fn get_up_to(url: &str, limit: usize) -> Result<String> {
    let bytes = fetch(url, limit, |_| {})?;
    String::from_utf8(bytes).map_err(|e| Error::new(format!("response is not UTF-8: {e}")))
}

pub fn missing(e: &Error) -> bool {
    e.status() == Some(404)
}

fn status_from_stderr(stderr: &str) -> Option<u16> {
    let marker = "The requested URL returned error: ";
    let at = stderr.find(marker)?;
    let digits: String = stderr[at + marker.len()..].chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

pub fn fetch(url: &str, limit: usize, mut so_far: impl FnMut(usize)) -> Result<Vec<u8>> {
    if !valid_url(url) {
        return Err(Error::new("only http and https URLs can be fetched"));
    }
    let limit = limit.max(1);
    let mut child = Command::new("curl")
        .args(["--fail", "--location", "--silent", "--show-error", "--globoff", "--proto", "=http,https", "--max-redirs", "10", "--url", url])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Error::new(format!("cannot start curl: {e}")))?;
    let mut stdout = child.stdout.take().ok_or_else(|| Error::new("cannot read the response"))?;
    let mut stderr = child.stderr.take().ok_or_else(|| Error::new("cannot read the error stream"))?;
    let errors = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stderr.read_to_string(&mut text);
        text
    });
    let mut out = Vec::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = match stdout.read(&mut buffer) {
            Ok(read) => read,
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Error::new(format!("cannot read the response: {error}")));
            }
        };
        if read == 0 {
            break;
        }
        if out.len() + read > limit {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Error::new("response is larger than the allowed limit"));
        }
        out.extend_from_slice(&buffer[..read]);
        so_far(out.len());
    }
    let status = child.wait().map_err(|e| Error::new(format!("cannot wait for curl: {e}")))?;
    let stderr = errors.join().unwrap_or_default().trim().to_string();
    if status.success() {
        Ok(out)
    } else if let Some(code) = status_from_stderr(&stderr) {
        Err(Error::http(code, stderr))
    } else if stderr.is_empty() {
        Err(Error::new(format!("download failed with {status}")))
    } else {
        Err(Error::new(stderr))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_http_urls_are_fetched() {
        assert!(fetch("file:///etc/passwd", 10, |_| {}).is_err());
        assert!(fetch("https://example.invalid\n--help", 10, |_| {}).is_err());
    }

    #[test]
    fn http_errors_are_recognized() {
        assert!(missing(&Error::http(404, "not found")));
        assert!(!missing(&Error::http(500, "server error")));
        assert_eq!(status_from_stderr("curl: (22) The requested URL returned error: 404"), Some(404));
    }
}
