use crate::error::{Error, Result};
use crate::net::pool::Scheme;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpUrl {
    pub scheme: Scheme,
    pub host: String,
    pub port: u16,
    pub path: String,
}

impl HttpUrl {
    pub fn parse(input: &str) -> Result<Self> {
        let input = input.trim();
        let Some((scheme_part, rest)) = input.split_once("://") else {
            return Err(Error::InvalidUrl(format!("缺少协议头: {input}")));
        };
        let scheme = match scheme_part.to_ascii_lowercase().as_str() {
            "http" => Scheme::Http,
            "https" => Scheme::Https,
            other => return Err(Error::InvalidUrl(format!("不支持的协议: {other}"))),
        };
        let (authority, path) = match rest.find(['/', '?', '#']) {
            Some(idx) => (&rest[..idx], &rest[idx..]),
            None => (rest, "/"),
        };

        let path = path.split('#').next().unwrap_or("");
        let path = if path.is_empty() {
            "/".to_string()
        } else if path.starts_with('?') {
            format!("/{path}")
        } else {
            path.to_string()
        };
        if path.chars().any(|c| c.is_control() || c == ' ') {
            return Err(Error::InvalidUrl(format!("路径包含空白或控制字符: {path}")));
        }

        let authority = authority
            .rsplit_once('@')
            .map(|(_, host)| host)
            .unwrap_or(authority);
        if authority.is_empty() {
            return Err(Error::InvalidUrl(format!("URL 缺少主机名: {input}")));
        }

        let (host, port) = if let Some(rest) = authority.strip_prefix('[') {
            let Some((host, tail)) = rest.split_once(']') else {
                return Err(Error::InvalidUrl(format!("IPv6 地址缺少 ]: {input}")));
            };
            let port = if tail.is_empty() {
                scheme.default_port()
            } else if let Some(port_str) = tail.strip_prefix(':') {
                port_str
                    .parse::<u16>()
                    .map_err(|_| Error::InvalidUrl(format!("非法端口: {port_str}")))?
            } else {
                return Err(Error::InvalidUrl(format!("非法主机部分: {authority}")));
            };
            (host.to_string(), port)
        } else if let Some((host, port_str)) = authority.rsplit_once(':') {
            let port = port_str
                .parse::<u16>()
                .map_err(|_| Error::InvalidUrl(format!("非法端口: {port_str}")))?;
            (host.to_string(), port)
        } else {
            (authority.to_string(), scheme.default_port())
        };

        if host.is_empty() {
            return Err(Error::InvalidUrl(format!("URL 缺少主机名: {input}")));
        }
        if host.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(Error::InvalidUrl(format!("主机名包含非法字符: {host}")));
        }
        if port == 0 {
            return Err(Error::InvalidUrl("端口不能为 0".into()));
        }

        Ok(Self {
            scheme,
            host: host.to_ascii_lowercase(),
            port,
            path,
        })
    }

    fn host_for_url(&self) -> String {
        if self.host.contains(':') {
            format!("[{}]", self.host)
        } else {
            self.host.clone()
        }
    }

    fn authority(&self, include_default_port: bool) -> String {
        let host = self.host_for_url();
        if include_default_port || self.port != self.scheme.default_port() {
            format!("{host}:{}", self.port)
        } else {
            host
        }
    }

    pub fn host_header(&self) -> String {
        self.authority(false)
    }

    pub fn to_url(&self) -> String {
        format!(
            "{}://{}{}",
            self.scheme.as_str(),
            self.authority(false),
            self.path
        )
    }

    fn path_without_query(&self) -> &str {
        match self.path.find('?') {
            Some(idx) => &self.path[..idx],
            None => &self.path,
        }
    }

    pub fn join(&self, location: &str) -> Result<HttpUrl> {
        let location = location.trim();
        if location.is_empty() {
            return Ok(self.clone());
        }
        if location.contains("://") {
            let candidate = location.split('#').next().unwrap_or(location);
            return Self::parse(candidate);
        }
        if let Some(rest) = location.strip_prefix("//") {
            let candidate = format!("{}://{}", self.scheme.as_str(), rest);
            let candidate = candidate.split('#').next().unwrap_or(&candidate);
            return Self::parse(candidate);
        }
        let (location_no_fragment, _) = match location.split_once('#') {
            Some((before, _)) => (before, true),
            None => (location, false),
        };
        let base = format!("{}://{}", self.scheme.as_str(), self.authority(false));
        if location_no_fragment.starts_with('/') {
            return Self::parse(&format!("{base}{location_no_fragment}"));
        }
        if location_no_fragment.starts_with('?') {
            return Self::parse(&format!(
                "{base}{}{}",
                self.path_without_query(),
                location_no_fragment
            ));
        }
        let base_path = self.path_without_query();
        let dir = match base_path.rfind('/') {
            Some(idx) => &base_path[..=idx],
            None => "/",
        };
        let relative = location_no_fragment
            .strip_prefix("./")
            .unwrap_or(location_no_fragment);
        Self::parse(&format!("{base}{dir}{relative}"))
    }
}
