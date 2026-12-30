use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::EndpointError;

pub const DEFAULT_SERVER_URL: &str = "http://127.0.0.1:8080/apis/insight.tolim.cn/v1";

pub fn default_sensitive_extensions() -> Vec<String> {
    [
        "doc", "docx", "xls", "xlsx", "ppt", "pptx", "pdf", "csv", "txt", "zip", "rar", "7z",
        "pem", "key", "env", "sql",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn default_true() -> bool {
    true
}

fn default_activity_interval() -> u64 {
    10
}

fn default_recording_interval() -> u64 {
    10
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EndpointPolicy {
    #[serde(default = "default_true")]
    pub capture_enabled: bool,
    #[serde(default = "default_true")]
    pub activity_enabled: bool,
    #[serde(default = "default_activity_interval")]
    pub activity_interval_secs: u64,
    #[serde(default = "default_true")]
    pub process_tracking_enabled: bool,
    #[serde(default = "default_true")]
    pub communication_tracking_enabled: bool,
    #[serde(default = "default_true")]
    pub internet_tracking_enabled: bool,
    #[serde(default)]
    pub domain_policy_enabled: bool,
    #[serde(default)]
    pub blocked_domains: Vec<String>,
    #[serde(default)]
    pub allowed_domains: Vec<String>,
    #[serde(default)]
    pub screen_recording_enabled: bool,
    #[serde(default = "default_recording_interval")]
    pub recording_frame_interval_secs: u64,
    #[serde(default = "default_true")]
    pub dlp_enabled: bool,
    #[serde(default = "default_true")]
    pub clipboard_dlp_enabled: bool,
    #[serde(default)]
    pub block_sensitive_clipboard: bool,
    #[serde(default = "default_sensitive_extensions")]
    pub sensitive_extensions: Vec<String>,
    #[serde(default)]
    pub sensitive_keywords: Vec<String>,
    #[serde(default)]
    pub watched_directories: Vec<String>,
    #[serde(default = "default_true")]
    pub remote_assistance_enabled: bool,
}

impl Default for EndpointPolicy {
    fn default() -> Self {
        Self {
            capture_enabled: true,
            activity_enabled: true,
            activity_interval_secs: default_activity_interval(),
            process_tracking_enabled: true,
            communication_tracking_enabled: true,
            internet_tracking_enabled: true,
            domain_policy_enabled: false,
            blocked_domains: Vec::new(),
            allowed_domains: Vec::new(),
            screen_recording_enabled: false,
            recording_frame_interval_secs: default_recording_interval(),
            dlp_enabled: true,
            clipboard_dlp_enabled: true,
            block_sensitive_clipboard: false,
            sensitive_extensions: default_sensitive_extensions(),
            sensitive_keywords: Vec::new(),
            watched_directories: Vec::new(),
            remote_assistance_enabled: true,
        }
    }
}

impl EndpointPolicy {
    pub fn normalize(mut self) -> Self {
        self.activity_interval_secs = self.activity_interval_secs.clamp(5, 3_600);
        self.recording_frame_interval_secs = self.recording_frame_interval_secs.clamp(2, 120);
        self.blocked_domains = normalize_domain_list(self.blocked_domains, 256);
        self.allowed_domains = normalize_domain_list(self.allowed_domains, 256);
        self.sensitive_extensions = normalize_list(
            self.sensitive_extensions
                .into_iter()
                .map(|item| item.trim().trim_start_matches('.').to_ascii_lowercase())
                .filter(|item| !item.is_empty() && item.len() <= 16)
                .collect(),
            64,
        );
        self.sensitive_keywords = normalize_list(
            self.sensitive_keywords
                .into_iter()
                .map(|item| item.trim().to_string())
                .filter(|item| !item.is_empty() && item.chars().count() <= 128)
                .collect(),
            64,
        );
        self.watched_directories = normalize_list(
            self.watched_directories
                .into_iter()
                .map(|item| item.trim().to_string())
                .filter(|item| !item.is_empty() && item.chars().count() <= 1024)
                .collect(),
            16,
        );
        self
    }

    pub fn validate(&self) -> Result<(), EndpointError> {
        if !(5..=3_600).contains(&self.activity_interval_secs) {
            return Err(EndpointError::InvalidConfig(
                "activityIntervalSecs must be between 5 and 3600".to_string(),
            ));
        }
        if !(2..=120).contains(&self.recording_frame_interval_secs) {
            return Err(EndpointError::InvalidConfig(
                "recordingFrameIntervalSecs must be between 2 and 120".to_string(),
            ));
        }
        validate_domain_rules("blockedDomains", &self.blocked_domains)?;
        validate_domain_rules("allowedDomains", &self.allowed_domains)?;
        if self.sensitive_extensions.len() > 64 {
            return Err(EndpointError::InvalidConfig(
                "sensitiveExtensions supports at most 64 entries".to_string(),
            ));
        }
        if self.sensitive_keywords.len() > 64 {
            return Err(EndpointError::InvalidConfig(
                "sensitiveKeywords supports at most 64 entries".to_string(),
            ));
        }
        if self.watched_directories.len() > 16 {
            return Err(EndpointError::InvalidConfig(
                "watchedDirectories supports at most 16 entries".to_string(),
            ));
        }
        Ok(())
    }
}

pub fn normalize_domain_rule(input: &str) -> Option<String> {
    let mut value = input.trim().to_ascii_lowercase();
    if let Some((scheme, rest)) = value.split_once("://") {
        if scheme.is_empty()
            || !scheme
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
        {
            return None;
        }
        value = rest.to_string();
    }
    if let Some(index) = value.find(['/', '?', '#']) {
        value.truncate(index);
    }
    if let Some((host, port)) = value.split_once(':') {
        if port.is_empty() || !port.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        value = host.to_string();
    }
    let value = value.trim().trim_matches('.');
    let (wildcard, host) = match value.strip_prefix("*.") {
        Some(rest) => (true, rest.trim_matches('.')),
        None => (false, value),
    };
    if host.is_empty()
        || !host
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    {
        return None;
    }
    let rule = if wildcard {
        format!("*.{host}")
    } else {
        host.to_string()
    };
    (rule.len() <= 253).then_some(rule)
}

pub fn normalize_domain_list(items: Vec<String>, limit: usize) -> Vec<String> {
    normalize_list(
        items
            .into_iter()
            .filter_map(|item| normalize_domain_rule(&item))
            .collect(),
        limit,
    )
}

fn validate_domain_rules(field: &str, rules: &[String]) -> Result<(), EndpointError> {
    if rules.len() > 256 {
        return Err(EndpointError::InvalidConfig(format!(
            "{field} supports at most 256 entries"
        )));
    }
    if rules
        .iter()
        .any(|rule| normalize_domain_rule(rule).as_deref() != Some(rule.as_str()))
    {
        return Err(EndpointError::InvalidConfig(format!(
            "{field} contains an invalid or non-normalized domain rule"
        )));
    }
    Ok(())
}

fn normalize_list(items: Vec<String>, limit: usize) -> Vec<String> {
    let mut output = Vec::new();
    for item in items {
        if output.len() >= limit {
            break;
        }
        if !output.iter().any(|existing| existing == &item) {
            output.push(item);
        }
    }
    output
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EndpointConfig {
    pub device_uid: String,
    pub device_name: String,
    pub server_url: String,
    pub enrollment_token: String,
    pub enabled: bool,
    pub auto_launch: bool,
    pub silent_start: bool,
    pub background_mode: bool,
    pub policy: EndpointPolicy,
}

impl Default for EndpointConfig {
    fn default() -> Self {
        Self {
            device_uid: Uuid::new_v4().to_string(),
            device_name: String::new(),
            server_url: DEFAULT_SERVER_URL.to_string(),
            enrollment_token: String::new(),
            enabled: true,
            auto_launch: true,
            silent_start: true,
            background_mode: true,
            policy: EndpointPolicy::default(),
        }
    }
}

impl EndpointConfig {
    pub fn normalize(mut self) -> Self {
        self.device_uid = self.device_uid.trim().to_string();
        if self.device_uid.is_empty() {
            self.device_uid = Uuid::new_v4().to_string();
        }
        self.device_name = self.device_name.trim().chars().take(128).collect();
        self.server_url = self.server_url.trim().trim_end_matches('/').to_string();
        self.enrollment_token = self.enrollment_token.trim().to_string();
        self.policy = self.policy.normalize();
        self
    }

    pub fn validate(&self) -> Result<(), EndpointError> {
        if !(8..=128).contains(&self.device_uid.len()) {
            return Err(EndpointError::InvalidConfig(
                "deviceUid must be between 8 and 128 characters".to_string(),
            ));
        }
        if !self.server_url.is_empty()
            && !self.server_url.starts_with("http://")
            && !self.server_url.starts_with("https://")
        {
            return Err(EndpointError::InvalidConfig(
                "serverUrl must use http:// or https://".to_string(),
            ));
        }
        if self.server_url.len() > 2048 {
            return Err(EndpointError::InvalidConfig(
                "serverUrl must be at most 2048 characters".to_string(),
            ));
        }
        if self.enrollment_token.chars().count() > 512 {
            return Err(EndpointError::InvalidConfig(
                "enrollmentToken must be at most 512 characters".to_string(),
            ));
        }
        self.policy.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_defaults_match_the_shared_contract() {
        let policy = EndpointPolicy::default();
        assert!(policy.capture_enabled);
        assert_eq!(policy.activity_interval_secs, 10);
        assert_eq!(policy.recording_frame_interval_secs, 10);
        assert!(!policy.screen_recording_enabled);
        assert!(!policy.domain_policy_enabled);
        assert!(policy.blocked_domains.is_empty());
        assert!(policy.allowed_domains.is_empty());
        assert_eq!(policy.sensitive_extensions, default_sensitive_extensions());
        let json = serde_json::to_value(&policy).unwrap();
        assert_eq!(json["activityIntervalSecs"], 10);
        assert_eq!(json["domainPolicyEnabled"], false);
        assert_eq!(json["blockedDomains"], serde_json::json!([]));
        assert_eq!(json["allowedDomains"], serde_json::json!([]));
        assert!(json.get("screenSnapshotsEnabled").is_none());
        assert!(json.get("snapshotIntervalSecs").is_none());
        assert_eq!(json["watchedDirectories"], serde_json::json!([]));
        let minimal: EndpointPolicy = serde_json::from_value(serde_json::json!({})).unwrap();
        assert!(!minimal.domain_policy_enabled);
        assert!(minimal.blocked_domains.is_empty());
        assert!(minimal.allowed_domains.is_empty());
    }

    #[test]
    fn policy_normalizes_lists_and_clamps_intervals() {
        let policy = EndpointPolicy {
            activity_interval_secs: 1,
            recording_frame_interval_secs: 0,
            blocked_domains: vec![
                " HTTPS://Example.COM.:8443/path?q=1 ".to_string(),
                "*.Ads.Example.com.".to_string(),
                "example.com".to_string(),
                "bad domain".to_string(),
                "example.com:notaport".to_string(),
            ],
            allowed_domains: vec!["*.Allowed.Example.".to_string(), String::new()],
            sensitive_extensions: vec![
                ".DOCX".to_string(),
                " docx ".to_string(),
                "".to_string(),
                "t".repeat(20),
            ],
            watched_directories: (0..30).map(|index| format!("/tmp/{index}")).collect(),
            ..EndpointPolicy::default()
        }
        .normalize();
        assert_eq!(policy.activity_interval_secs, 5);
        assert_eq!(policy.recording_frame_interval_secs, 2);
        assert_eq!(
            policy.blocked_domains,
            vec!["example.com".to_string(), "*.ads.example.com".to_string()]
        );
        assert_eq!(
            policy.allowed_domains,
            vec!["*.allowed.example".to_string()]
        );
        assert_eq!(policy.sensitive_extensions, vec!["docx".to_string()]);
        assert_eq!(policy.watched_directories.len(), 16);
        assert!(policy.validate().is_ok());
    }

    #[test]
    fn domain_rule_normalization_strips_scheme_path_port_and_preserves_wildcard() {
        assert_eq!(
            normalize_domain_rule("HTTPS://Example.COM.:8443/path?q=1#frag").as_deref(),
            Some("example.com")
        );
        assert_eq!(
            normalize_domain_rule("*.Example.COM.").as_deref(),
            Some("*.example.com")
        );
        assert_eq!(
            normalize_domain_rule("..example.com..").as_deref(),
            Some("example.com")
        );
        assert_eq!(
            normalize_domain_rule("*.example.com:443/path").as_deref(),
            Some("*.example.com")
        );
        assert_eq!(
            normalize_domain_rule("sub-domain.example.com").as_deref(),
            Some("sub-domain.example.com")
        );
        assert!(normalize_domain_rule("").is_none());
        assert!(normalize_domain_rule("   ").is_none());
        assert!(normalize_domain_rule(".").is_none());
        assert!(normalize_domain_rule("bad domain").is_none());
        assert!(normalize_domain_rule("example.com:abc").is_none());
        assert!(normalize_domain_rule("*example.com").is_none());
        assert!(normalize_domain_rule("a*b.example.com").is_none());
        assert!(normalize_domain_rule("http://").is_none());
        assert!(normalize_domain_rule(&"a".repeat(253)).is_some());
        assert!(normalize_domain_rule(&"a".repeat(254)).is_none());
        assert!(normalize_domain_rule(&format!("*.{}", "a".repeat(251))).is_some());
        assert!(normalize_domain_rule(&format!("*.{}", "a".repeat(252))).is_none());
    }

    #[test]
    fn domain_list_normalization_dedupes_and_truncates() {
        let rules: Vec<String> = (0..300)
            .map(|index| format!("Host{index}.Example.com."))
            .collect();
        let normalized = normalize_domain_list(rules, 256);
        assert_eq!(normalized.len(), 256);
        assert_eq!(normalized[0], "host0.example.com");
        assert_eq!(normalized[255], "host255.example.com");
        let deduped = normalize_domain_list(
            vec!["Example.com".to_string(), "example.com".to_string()],
            256,
        );
        assert_eq!(deduped, vec!["example.com".to_string()]);
    }

    #[test]
    fn policy_validation_rejects_invalid_and_oversized_domain_lists() {
        let valid = EndpointPolicy {
            domain_policy_enabled: true,
            blocked_domains: vec!["example.com".to_string(), "*.ads.example.com".to_string()],
            allowed_domains: vec!["allowed.example".to_string()],
            ..EndpointPolicy::default()
        };
        assert!(valid.validate().is_ok());

        let unnormalized = EndpointPolicy {
            blocked_domains: vec!["Example.com".to_string()],
            ..EndpointPolicy::default()
        };
        assert!(unnormalized.validate().is_err());

        let invalid = EndpointPolicy {
            allowed_domains: vec!["bad domain".to_string()],
            ..EndpointPolicy::default()
        };
        assert!(invalid.validate().is_err());

        let too_many = EndpointPolicy {
            blocked_domains: vec!["example.com".to_string(); 257],
            ..EndpointPolicy::default()
        };
        assert!(too_many.validate().is_err());
    }

    #[test]
    fn config_validates_server_url_and_generates_device_uid() {
        let config = EndpointConfig {
            device_uid: String::new(),
            server_url: " ftp://example.com/ ".to_string(),
            ..EndpointConfig::default()
        }
        .normalize();
        assert!(!config.device_uid.is_empty());
        assert_eq!(config.server_url, "ftp://example.com");
        assert!(config.validate().is_err());
        let valid = EndpointConfig::default().normalize();
        assert!(valid.validate().is_ok());
    }
}
