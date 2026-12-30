use std::sync::LazyLock;

use regex::{Regex, RegexBuilder};

use crate::model::Severity;

const MAX_PREVIEW_CHARS: usize = 120;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SensitiveMatch {
    pub rule: String,
    pub severity: Severity,
    pub preview: String,
    pub keyword: Option<String>,
    pub token_type: Option<String>,
}

struct RawHit {
    rule: &'static str,
    severity: Severity,
    start: usize,
    end: usize,
    raw: String,
    keyword: Option<String>,
    token_type: Option<&'static str>,
}

static ID_CARD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"[1-9][0-9]{5}(?:19|20)[0-9]{2}(?:0[1-9]|1[0-2])(?:0[1-9]|[12][0-9]|3[01])[0-9]{3}[0-9Xx]",
    )
    .expect("valid id card regex")
});

static BANK_CARD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[0-9](?:[ -]?[0-9]){15,18}").expect("valid bank card regex"));

static API_TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:sk-[A-Za-z0-9_-]{16,}|ghp_[A-Za-z0-9]{20,}|AKIA[0-9A-Z]{16}|xox[abpr]-[A-Za-z0-9-]{10,}|eyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,})")
        .expect("valid api token regex")
});

static PASSWORD_ASSIGNMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)(?:password|passwd|pwd|secret|密码)\s*[:=：]\s*([^\s,;，；"'“”]{3,128})"#)
        .expect("valid password regex")
});

static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}").expect("valid email regex")
});

static PHONE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"1[3-9][0-9]{9}").expect("valid phone regex"));

pub(crate) fn detect_sensitive(text: &str, keywords: &[String]) -> Vec<SensitiveMatch> {
    let hits = collect_hits(text, keywords);
    if hits.is_empty() {
        return Vec::new();
    }
    let preview = build_masked_preview(text, &hits);
    let mut results = Vec::new();
    for rule in [
        "api_token",
        "password",
        "id_card",
        "bank_card",
        "phone",
        "email",
    ] {
        if let Some(hit) = hits.iter().find(|hit| hit.rule == rule) {
            results.push(SensitiveMatch {
                rule: rule.to_string(),
                severity: hit.severity,
                preview: preview.clone(),
                keyword: None,
                token_type: hit.token_type.map(str::to_string),
            });
        }
    }
    let mut seen_keywords: Vec<String> = Vec::new();
    for hit in hits.iter().filter(|hit| hit.rule == "keyword") {
        if let Some(keyword) = &hit.keyword
            && !seen_keywords.iter().any(|seen| seen == keyword)
        {
            seen_keywords.push(keyword.clone());
            results.push(SensitiveMatch {
                rule: "keyword".to_string(),
                severity: hit.severity,
                preview: preview.clone(),
                keyword: Some(keyword.clone()),
                token_type: None,
            });
        }
    }
    results
}

pub(crate) fn mask_secret(secret: &str) -> String {
    let chars: Vec<char> = secret.chars().collect();
    if chars.len() <= 4 {
        return "****".to_string();
    }
    let keep = if chars.len() >= 16 {
        3
    } else if chars.len() >= 8 {
        2
    } else {
        1
    };
    let mut masked = String::new();
    masked.extend(chars.iter().take(keep));
    masked.push_str("****");
    masked.extend(chars.iter().skip(chars.len() - keep));
    masked
}

fn collect_hits(text: &str, keywords: &[String]) -> Vec<RawHit> {
    let mut hits = Vec::new();
    let mut claimed: Vec<(usize, usize)> = Vec::new();

    for matched in API_TOKEN.find_iter(text) {
        let start = matched.start();
        let end = matched.end();
        if !word_boundaries(text, start, end) || overlaps(&claimed, start, end) {
            continue;
        }
        let raw = matched.as_str();
        let token_type = token_type(raw);
        claimed.push((start, end));
        hits.push(RawHit {
            rule: "api_token",
            severity: Severity::Critical,
            start,
            end,
            raw: raw.to_string(),
            keyword: None,
            token_type,
        });
    }

    let mut id_ranges = Vec::new();
    for matched in ID_CARD.find_iter(text) {
        let start = matched.start();
        let end = matched.end();
        if !word_boundaries(text, start, end) || overlaps(&claimed, start, end) {
            continue;
        }
        id_ranges.push((start, end));
        claimed.push((start, end));
        hits.push(RawHit {
            rule: "id_card",
            severity: Severity::High,
            start,
            end,
            raw: matched.as_str().to_string(),
            keyword: None,
            token_type: None,
        });
    }

    for matched in BANK_CARD.find_iter(text) {
        let start = matched.start();
        let end = matched.end();
        if !word_boundaries(text, start, end)
            || overlaps(&claimed, start, end)
            || overlaps(&id_ranges, start, end)
        {
            continue;
        }
        let digits: String = matched
            .as_str()
            .chars()
            .filter(char::is_ascii_digit)
            .collect();
        if !(16..=19).contains(&digits.len()) || !luhn_valid(&digits) {
            continue;
        }
        claimed.push((start, end));
        hits.push(RawHit {
            rule: "bank_card",
            severity: Severity::High,
            start,
            end,
            raw: matched.as_str().to_string(),
            keyword: None,
            token_type: None,
        });
    }

    for capture in PASSWORD_ASSIGNMENT.captures_iter(text) {
        let Some(value) = capture.get(1) else {
            continue;
        };
        let start = value.start();
        let end = value.end();
        if overlaps(&claimed, start, end) {
            continue;
        }
        claimed.push((start, end));
        hits.push(RawHit {
            rule: "password",
            severity: Severity::Critical,
            start,
            end,
            raw: value.as_str().to_string(),
            keyword: None,
            token_type: None,
        });
    }

    for matched in EMAIL.find_iter(text) {
        let start = matched.start();
        let end = matched.end();
        if !email_boundaries(text, start, end) || overlaps(&claimed, start, end) {
            continue;
        }
        claimed.push((start, end));
        hits.push(RawHit {
            rule: "email",
            severity: Severity::High,
            start,
            end,
            raw: matched.as_str().to_string(),
            keyword: None,
            token_type: None,
        });
    }

    for matched in PHONE.find_iter(text) {
        let start = matched.start();
        let end = matched.end();
        if !digit_boundaries(text, start, end) || overlaps(&claimed, start, end) {
            continue;
        }
        claimed.push((start, end));
        hits.push(RawHit {
            rule: "phone",
            severity: Severity::High,
            start,
            end,
            raw: matched.as_str().to_string(),
            keyword: None,
            token_type: None,
        });
    }

    for keyword in keywords {
        let keyword = keyword.trim();
        if keyword.is_empty() {
            continue;
        }
        let escaped = regex::escape(keyword);
        let Ok(regex) = RegexBuilder::new(&escaped).case_insensitive(true).build() else {
            continue;
        };
        for matched in regex.find_iter(text) {
            let start = matched.start();
            let end = matched.end();
            if overlaps(&claimed, start, end) {
                continue;
            }
            claimed.push((start, end));
            hits.push(RawHit {
                rule: "keyword",
                severity: Severity::Critical,
                start,
                end,
                raw: matched.as_str().to_string(),
                keyword: Some(keyword.to_string()),
                token_type: None,
            });
        }
    }

    hits
}

fn build_masked_preview(text: &str, hits: &[RawHit]) -> String {
    let mut ranges: Vec<(usize, usize)> = hits.iter().map(|hit| (hit.start, hit.end)).collect();
    ranges.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (start, end) in ranges {
        if let Some(last) = merged.last_mut()
            && start <= last.1
        {
            last.1 = last.1.max(end);
            continue;
        }
        merged.push((start, end));
    }
    let mut preview = text.to_string();
    for (start, end) in merged.into_iter().rev() {
        if start < end && end <= preview.len() {
            let masked = mask_secret(&preview[start..end]);
            preview.replace_range(start..end, &masked);
        }
    }
    if preview.chars().count() > MAX_PREVIEW_CHARS {
        preview = preview.chars().take(MAX_PREVIEW_CHARS).collect();
        preview.push('…');
    }
    for hit in hits {
        if !hit.raw.is_empty() && preview.contains(&hit.raw) {
            preview = preview.replace(&hit.raw, &mask_secret(&hit.raw));
        }
    }
    preview
}

fn overlaps(ranges: &[(usize, usize)], start: usize, end: usize) -> bool {
    ranges
        .iter()
        .any(|(range_start, range_end)| start < *range_end && *range_start < end)
}

fn word_boundaries(text: &str, start: usize, end: usize) -> bool {
    let before = text[..start].chars().next_back();
    let after = text[end..].chars().next();
    !before.is_some_and(is_word_char) && !after.is_some_and(is_word_char)
}

fn email_boundaries(text: &str, start: usize, end: usize) -> bool {
    let before = text[..start].chars().next_back();
    let after = text[end..].chars().next();
    let local_char =
        |ch: char| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '%' | '+' | '-');
    !before.is_some_and(local_char) && !after.is_some_and(is_word_char)
}

fn digit_boundaries(text: &str, start: usize, end: usize) -> bool {
    let before = text[..start].chars().next_back();
    let after = text[end..].chars().next();
    !before.is_some_and(|ch| ch.is_ascii_digit()) && !after.is_some_and(|ch| ch.is_ascii_digit())
}

fn is_word_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

fn token_type(raw: &str) -> Option<&'static str> {
    if raw.starts_with("sk-") {
        Some("openai")
    } else if raw.starts_with("ghp_") {
        Some("github")
    } else if raw.starts_with("AKIA") {
        Some("aws")
    } else if raw.starts_with("xox") {
        Some("slack")
    } else if raw.starts_with("eyJ") {
        Some("jwt")
    } else {
        None
    }
}

fn luhn_valid(digits: &str) -> bool {
    let mut sum = 0_u32;
    let mut double = false;
    for ch in digits.chars().rev() {
        let Some(mut digit) = ch.to_digit(10) else {
            return false;
        };
        if double {
            digit *= 2;
            if digit > 9 {
                digit -= 9;
            }
        }
        sum += digit;
        double = !double;
    }
    sum % 10 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_masked(preview: &str, secret: &str) {
        assert!(
            !preview.contains(secret),
            "preview exposed secret: {preview}"
        );
        assert!(preview.contains('*'), "preview was not masked: {preview}");
    }

    #[test]
    fn detects_and_masks_id_card() {
        let secret = "11010519491231002X";
        let matches = detect_sensitive(&format!("身份证号：{secret}，请核对"), &[]);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].rule, "id_card");
        assert_eq!(matches[0].severity, Severity::High);
        assert_masked(&matches[0].preview, secret);
    }

    #[test]
    fn detects_bank_card_only_when_luhn_is_valid() {
        let valid = "4111111111111111";
        let matches = detect_sensitive(&format!("银行卡 {valid}"), &[]);
        assert!(matches.iter().any(|item| item.rule == "bank_card"));
        assert_masked(&matches[0].preview, valid);

        let invalid = "4111111111111112";
        let matches = detect_sensitive(&format!("银行卡 {invalid}"), &[]);
        assert!(matches.is_empty());
    }

    #[test]
    fn detects_phone_email_tokens_passwords_and_keywords() {
        let phone = "13812345678";
        let phone_matches = detect_sensitive(&format!("电话 {phone}"), &[]);
        assert_eq!(phone_matches.len(), 1);
        assert_eq!(phone_matches[0].rule, "phone");
        assert_masked(&phone_matches[0].preview, phone);

        let email = "alice@example.com";
        let email_matches = detect_sensitive(&format!("邮箱 {email}"), &[]);
        assert_eq!(email_matches.len(), 1);
        assert_eq!(email_matches[0].rule, "email");
        assert_masked(&email_matches[0].preview, email);

        let tokens = [
            "sk-1234567890abcdef1234567890",
            "ghp_1234567890abcdefghijklmnopqrstuv",
            "AKIAABCDEFGHIJKLMNOP",
            "xoxb-1234567890-abcdefghij",
            "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.signature123",
        ];
        for token in tokens {
            let matches = detect_sensitive(&format!("token={token}"), &[]);
            let token_match = matches
                .iter()
                .find(|item| item.rule == "api_token")
                .expect("api token detection");
            assert!(token_match.token_type.is_some());
            assert_masked(&token_match.preview, token);
        }

        let password = "Sup3rSecret!";
        let matches = detect_sensitive(&format!("password={password}"), &[]);
        let password_match = matches
            .iter()
            .find(|item| item.rule == "password")
            .expect("password detection");
        assert_eq!(password_match.severity, Severity::Critical);
        assert_masked(&password_match.preview, password);

        let chinese_password = "Abc12345";
        let matches = detect_sensitive(&format!("密码：{chinese_password}"), &[]);
        assert!(matches.iter().any(|item| item.rule == "password"));
        assert_masked(&matches[0].preview, chinese_password);

        let keyword = "绝密项目";
        let matches = detect_sensitive("这是绝密项目的内部资料", &[keyword.to_string()]);
        let keyword_match = matches
            .iter()
            .find(|item| item.rule == "keyword")
            .expect("keyword detection");
        assert_eq!(keyword_match.keyword.as_deref(), Some(keyword));
        assert_masked(&keyword_match.preview, keyword);

        let matches = detect_sensitive(
            "Contains secretkeyword value",
            &["SecretKeyword".to_string()],
        );
        assert!(matches.iter().any(|item| item.rule == "keyword"));
        assert_masked(&matches[0].preview, "secretkeyword");
    }

    #[test]
    fn does_not_flag_plain_text() {
        assert!(detect_sensitive("hello world 12345", &[]).is_empty());
        assert!(detect_sensitive("", &[]).is_empty());
    }

    #[test]
    fn mask_secret_never_returns_the_secret() {
        for secret in ["abc", "abcde", "password", "11010519491231002X"] {
            let masked = mask_secret(secret);
            assert_ne!(masked, secret);
            assert!(masked.contains('*'));
            assert!(!masked.contains(secret));
        }
    }
}
