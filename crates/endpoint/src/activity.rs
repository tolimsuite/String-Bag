use std::sync::Arc;

use url::Url;

use crate::storage::truncate_text;

pub(crate) type ForegroundFn = Arc<dyn Fn() -> Result<ForegroundActivity, String> + Send + Sync>;

const APP_FIELD_LIMIT: usize = 1024;
const WINDOW_FIELD_LIMIT: usize = 1024;
const PROCESS_FIELD_LIMIT: usize = 256;
const URL_FIELD_LIMIT: usize = 1024;
const DOMAIN_FIELD_LIMIT: usize = 255;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ForegroundActivity {
    pub app_name: String,
    pub window_title: String,
    pub pid: Option<u32>,
    pub process_name: Option<String>,
}

impl ForegroundActivity {
    pub(crate) fn summary(&self) -> String {
        if self.window_title.is_empty() {
            self.app_name.clone()
        } else {
            format!("{}：{}", self.app_name, self.window_title)
        }
    }

    pub(crate) fn key(&self) -> ActivityKey {
        ActivityKey {
            app_name: self.app_name.clone(),
            window_title: self.window_title.clone(),
            pid: self.pid,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ActivityKey {
    pub app_name: String,
    pub window_title: String,
    pub pid: Option<u32>,
}

pub(crate) fn current_foreground() -> Result<ForegroundActivity, String> {
    let window = active_win_pos_rs::get_active_window()
        .map_err(|_| "active window is unavailable".to_string())?;
    let process_name = window
        .process_path
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(|name| truncate_text(name, PROCESS_FIELD_LIMIT));
    let raw_app = window.app_name.trim();
    let app_name = if raw_app.is_empty() {
        process_name
            .clone()
            .unwrap_or_else(|| "未知应用".to_string())
    } else {
        truncate_text(raw_app, APP_FIELD_LIMIT)
    };
    let window_title = truncate_text(window.title.trim(), WINDOW_FIELD_LIMIT);
    let pid = u32::try_from(window.process_id).ok();
    Ok(ForegroundActivity {
        app_name,
        window_title,
        pid,
        process_name,
    })
}

pub(crate) fn is_browser_app(app: &str) -> bool {
    let lower = app.trim().to_lowercase();
    if lower.is_empty() {
        return false;
    }
    let contains_any = [
        "safari",
        "chrome",
        "chromium",
        "firefox",
        "brave",
        "opera",
        "360",
        "qq浏览器",
        "qqbrowser",
        "microsoft edge",
        "msedge",
    ]
    .iter()
    .any(|name| lower.contains(name));
    contains_any
        || lower == "arc"
        || lower.starts_with("arc ")
        || lower == "edge"
        || lower.ends_with(" edge")
}

pub(crate) fn is_communication_app(app: &str) -> bool {
    if is_browser_app(app) {
        return false;
    }
    let lower = app.trim().to_lowercase();
    if lower.is_empty() {
        return false;
    }
    if [
        "wechat",
        "微信",
        "wecom",
        "企业微信",
        "dingtalk",
        "钉钉",
        "feishu",
        "lark",
        "飞书",
        "telegram",
        "whatsapp",
        "slack",
        "zoom",
        "teams",
        "tencent meeting",
        "腾讯会议",
    ]
    .iter()
    .any(|name| lower.contains(name))
    {
        return true;
    }
    let qq_excluded = lower.contains("浏览器")
        || lower.contains("browser")
        || lower.contains("music")
        || lower.contains("音乐");
    !qq_excluded
        && (lower == "qq"
            || lower.starts_with("qq ")
            || lower.starts_with("qq-")
            || lower.ends_with(" qq"))
}

pub(crate) fn extract_http_url(title: &str) -> Option<(String, Option<String>)> {
    let position = ["http://", "https://"]
        .into_iter()
        .filter_map(|scheme| title.find(scheme))
        .min()?;
    let rest = &title[position..];
    let end = rest
        .char_indices()
        .find(|(_, ch)| {
            ch.is_whitespace()
                || matches!(
                    ch,
                    '"' | '\'' | '<' | '>' | '，' | '。' | '、' | '；' | '：' | '）' | '】'
                )
        })
        .map(|(index, _)| index)
        .unwrap_or(rest.len());
    let candidate = rest[..end].trim_end_matches([
        '.', ',', ';', ':', '!', '?', ')', ']', '}', '，', '。', '；', '：', '）', '】',
    ]);
    if candidate.is_empty() {
        return None;
    }
    let parsed = Url::parse(candidate).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    let host = parsed.host_str()?;
    let host = host.trim_end_matches('.');
    if host.is_empty() {
        return None;
    }
    let plausible =
        host.contains('.') || host == "localhost" || host.parse::<std::net::IpAddr>().is_ok();
    if !plausible {
        return None;
    }
    let url = truncate_text(parsed.as_str(), URL_FIELD_LIMIT);
    let domain = truncate_text(&host.to_lowercase(), DOMAIN_FIELD_LIMIT);
    Some((url, Some(domain)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_communication_and_browser_apps() {
        for app in [
            "WeChat",
            "微信",
            "QQ",
            "DingTalk",
            "钉钉",
            "Feishu",
            "Lark",
            "飞书",
            "WeCom",
            "企业微信",
            "Telegram",
            "WhatsApp",
            "Slack",
            "Zoom",
            "Microsoft Teams",
            "腾讯会议",
        ] {
            assert!(is_communication_app(app), "{app} should be communication");
            assert!(!is_browser_app(app), "{app} should not be a browser");
        }
        for app in [
            "Safari",
            "Google Chrome",
            "Chromium",
            "Microsoft Edge",
            "Firefox",
            "Arc",
            "Brave Browser",
            "Opera",
            "360安全浏览器",
            "QQ浏览器",
        ] {
            assert!(is_browser_app(app), "{app} should be a browser");
            assert!(
                !is_communication_app(app),
                "{app} should not be communication"
            );
        }
        assert!(!is_communication_app("Finder"));
        assert!(!is_communication_app("QQ音乐"));
        assert!(!is_browser_app("Finder"));
    }

    #[test]
    fn extracts_only_obvious_http_urls_from_titles() {
        let (url, domain) =
            extract_http_url("GitHub - https://github.com/foo/bar - Google Chrome").unwrap();
        assert_eq!(url, "https://github.com/foo/bar");
        assert_eq!(domain.as_deref(), Some("github.com"));

        let (url, domain) =
            extract_http_url("Example (http://example.com:8080/path?q=1).").unwrap();
        assert_eq!(url, "http://example.com:8080/path?q=1");
        assert_eq!(domain.as_deref(), Some("example.com"));

        assert!(extract_http_url("No link here").is_none());
        assert!(extract_http_url("https://").is_none());
        assert!(extract_http_url("ftp://example.com/file").is_none());
        assert!(extract_http_url("https://not a url").is_none());
    }

    #[test]
    fn activity_summary_uses_app_and_window_title() {
        let activity = ForegroundActivity {
            app_name: "Safari".to_string(),
            window_title: "Home".to_string(),
            pid: Some(42),
            process_name: Some("Safari".to_string()),
        };
        assert_eq!(activity.summary(), "Safari：Home");
        let empty_title = ForegroundActivity {
            window_title: String::new(),
            ..activity
        };
        assert_eq!(empty_title.summary(), "Safari");
    }
}
