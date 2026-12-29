use std::io::{BufRead, Read};

use crate::error::{Error, Result};
use crate::net::pool::PooledConnection;

const MAX_LINE_BYTES: usize = 64 * 1024;
const MAX_HEADERS: usize = 256;
const MAX_INFORMATIONAL_RESPONSES: usize = 8;

pub(crate) struct ResponseHead {
    pub(crate) version: String,
    pub(crate) status: u16,
    pub(crate) headers: Vec<(String, String)>,
}

fn read_line_limited(conn: &mut PooledConnection, max: usize) -> Result<Vec<u8>> {
    let mut line = Vec::new();
    loop {
        let (found, used) = {
            let buf = conn.fill_buf()?;
            if buf.is_empty() {
                return Err(Error::Io {
                    kind: std::io::ErrorKind::UnexpectedEof,
                    message: "连接在读取响应行时被关闭".into(),
                });
            }
            match buf.iter().position(|&b| b == b'\n') {
                Some(pos) => {
                    if line.len() + pos + 1 > max {
                        return Err(Error::Protocol("响应行过长".into()));
                    }
                    line.extend_from_slice(&buf[..=pos]);
                    (true, pos + 1)
                }
                None => {
                    let len = buf.len();
                    if line.len() + len > max {
                        return Err(Error::Protocol("响应行过长".into()));
                    }
                    line.extend_from_slice(buf);
                    (false, len)
                }
            }
        };
        conn.consume(used);
        if found {
            return Ok(line);
        }
    }
}

pub(crate) fn read_head(conn: &mut PooledConnection) -> Result<ResponseHead> {
    for _ in 0..MAX_INFORMATIONAL_RESPONSES {
        let line = read_line_limited(conn, MAX_LINE_BYTES)?;
        let status_line = String::from_utf8_lossy(&line);
        let status_line = status_line.trim_end_matches(['\r', '\n']);
        let mut parts = status_line.splitn(3, ' ');
        let version = parts.next().unwrap_or("");
        if !version.starts_with("HTTP/") {
            return Err(Error::Protocol(format!("非法状态行: `{status_line}`")));
        }
        let status_str = parts
            .next()
            .ok_or_else(|| Error::Protocol(format!("状态行缺少状态码: `{status_line}`")))?;
        let status: u16 = status_str
            .parse()
            .map_err(|_| Error::Protocol(format!("非法状态码: `{status_str}`")))?;

        let mut headers = Vec::new();
        loop {
            let line = read_line_limited(conn, MAX_LINE_BYTES)?;
            if line == b"\r\n" || line == b"\n" {
                break;
            }
            let text = String::from_utf8_lossy(&line);
            let text = text.trim_end_matches(['\r', '\n']);
            let Some((name, value)) = text.split_once(':') else {
                return Err(Error::Protocol(format!("非法响应头: `{text}`")));
            };
            let name = name.trim().to_ascii_lowercase();
            if name.is_empty() {
                return Err(Error::Protocol("响应头名称为空".into()));
            }
            headers.push((name, value.trim().to_string()));
            if headers.len() > MAX_HEADERS {
                return Err(Error::Protocol("响应头数量过多".into()));
            }
        }

        if (100..200).contains(&status) && status != 101 {
            continue;
        }
        return Ok(ResponseHead {
            version: version.to_ascii_uppercase(),
            status,
            headers,
        });
    }
    Err(Error::Protocol("1xx 临时响应次数过多".into()))
}

pub(crate) fn read_chunked_body(
    conn: &mut PooledConnection,
    max: Option<usize>,
) -> Result<Vec<u8>> {
    let mut body = Vec::new();
    loop {
        let line = read_line_limited(conn, MAX_LINE_BYTES)?;
        let text = String::from_utf8_lossy(&line);
        let size_part = text.trim().split(';').next().unwrap_or("").trim();
        let size = usize::from_str_radix(size_part, 16)
            .map_err(|_| Error::Protocol(format!("非法 chunk 大小: `{size_part}`")))?;
        if size == 0 {
            let mut trailers = 0usize;
            loop {
                let line = read_line_limited(conn, MAX_LINE_BYTES)?;
                if line == b"\r\n" || line == b"\n" {
                    break;
                }
                trailers += 1;
                if trailers > MAX_HEADERS {
                    return Err(Error::Protocol("chunk trailer 过多".into()));
                }
            }
            break;
        }
        if let Some(limit) = max
            && body.len().saturating_add(size) > limit
        {
            return Err(Error::ResponseTooLarge(limit));
        }
        let start = body.len();
        body.resize(start + size, 0);
        conn.read_exact(&mut body[start..])?;
        let mut crlf = [0u8; 2];
        conn.read_exact(&mut crlf)?;
        if &crlf != b"\r\n" {
            return Err(Error::Protocol("chunk 数据末尾缺少 CRLF".into()));
        }
    }
    Ok(body)
}

pub(crate) fn read_to_end_limited(
    conn: &mut PooledConnection,
    max: Option<usize>,
    out: &mut Vec<u8>,
) -> Result<usize> {
    let mut buf = [0u8; 8192];
    let mut total = 0usize;
    loop {
        let n = conn.read(&mut buf)?;
        if n == 0 {
            break;
        }
        if let Some(limit) = max
            && total + n > limit
        {
            return Err(Error::ResponseTooLarge(limit));
        }
        out.extend_from_slice(&buf[..n]);
        total += n;
    }
    Ok(total)
}
