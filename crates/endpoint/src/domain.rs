use crate::config::EndpointPolicy;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DomainBlock {
    pub host: String,
    pub rule: Option<String>,
    pub reason: &'static str,
}

pub(crate) fn evaluate_domain_access(
    policy: &EndpointPolicy,
    host: &str,
) -> Result<String, DomainBlock> {
    let normalized = normalize_host(host).unwrap_or_default();
    if !policy.domain_policy_enabled {
        return Ok(normalized);
    }
    if let Some(rule) = policy
        .blocked_domains
        .iter()
        .find(|rule| domain_rule_matches(rule, &normalized))
    {
        return Err(DomainBlock {
            host: normalized,
            rule: Some(rule.clone()),
            reason: "blocked",
        });
    }
    if policy.allowed_domains.is_empty()
        || policy
            .allowed_domains
            .iter()
            .any(|rule| domain_rule_matches(rule, &normalized))
    {
        return Ok(normalized);
    }
    Err(DomainBlock {
        host: normalized,
        rule: None,
        reason: "not_allowed",
    })
}

pub(crate) fn normalize_host(input: &str) -> Option<String> {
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
    if value.starts_with('[') {
        let end = value.find(']')?;
        value.truncate(end + 1);
    } else if let Some((host, port)) = value.split_once(':') {
        if port.is_empty() || !port.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        value = host.to_string();
    }
    let normalized = value.trim().trim_matches('.').to_string();
    if normalized.is_empty()
        || normalized.len() > 253
        || !normalized.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':' | b'[' | b']')
        })
    {
        return None;
    }
    Some(normalized)
}

pub(crate) fn domain_rule_matches(rule: &str, host: &str) -> bool {
    if host.is_empty() {
        return false;
    }
    if let Some(suffix) = rule.strip_prefix("*.") {
        host.len() > suffix.len() + 1
            && host.ends_with(suffix)
            && host.as_bytes()[host.len() - suffix.len() - 1] == b'.'
    } else {
        host == rule
            || (host.len() > rule.len() + 1
                && host.ends_with(rule)
                && host.as_bytes()[host.len() - rule.len() - 1] == b'.')
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::EndpointPolicy;

    fn policy(blocked: &[&str], allowed: &[&str]) -> EndpointPolicy {
        EndpointPolicy {
            domain_policy_enabled: true,
            blocked_domains: blocked.iter().map(|rule| rule.to_string()).collect(),
            allowed_domains: allowed.iter().map(|rule| rule.to_string()).collect(),
            ..EndpointPolicy::default()
        }
        .normalize()
    }

    #[test]
    fn exact_rule_matches_apex_and_subdomains() {
        let policy = policy(&["example.com"], &[]);
        let apex = evaluate_domain_access(&policy, "example.com").unwrap_err();
        assert_eq!(apex.host, "example.com");
        assert_eq!(apex.rule.as_deref(), Some("example.com"));
        assert_eq!(apex.reason, "blocked");
        assert!(evaluate_domain_access(&policy, "a.example.com").is_err());
        assert!(evaluate_domain_access(&policy, "a.b.example.com").is_err());
        assert!(evaluate_domain_access(&policy, "notexample.com").is_ok());
        assert!(evaluate_domain_access(&policy, "example.com.evil").is_ok());
        let block = evaluate_domain_access(&policy, "sub.example.com").unwrap_err();
        assert_eq!(block.rule.as_deref(), Some("example.com"));
        assert_eq!(block.reason, "blocked");
    }

    #[test]
    fn wildcard_rule_matches_subdomains_only() {
        let policy = policy(&["*.example.com"], &[]);
        assert!(evaluate_domain_access(&policy, "example.com").is_ok());
        assert!(evaluate_domain_access(&policy, "notexample.com").is_ok());
        assert!(evaluate_domain_access(&policy, "example.com.evil").is_ok());
        assert!(evaluate_domain_access(&policy, "a.example.com").is_err());
        assert!(evaluate_domain_access(&policy, "a.b.example.com").is_err());
    }

    #[test]
    fn disabled_policy_allows_every_host() {
        let policy = EndpointPolicy {
            domain_policy_enabled: false,
            blocked_domains: vec!["example.com".to_string()],
            allowed_domains: vec!["allowed.example".to_string()],
            ..EndpointPolicy::default()
        }
        .normalize();
        assert!(evaluate_domain_access(&policy, "example.com").is_ok());
        assert!(evaluate_domain_access(&policy, "other.example").is_ok());
    }

    #[test]
    fn allowlist_mode_requires_a_match() {
        let policy = policy(&[], &["allowed.example"]);
        assert!(evaluate_domain_access(&policy, "allowed.example").is_ok());
        assert!(evaluate_domain_access(&policy, "api.allowed.example").is_ok());
        let block = evaluate_domain_access(&policy, "other.example").unwrap_err();
        assert_eq!(block.rule, None);
        assert_eq!(block.reason, "not_allowed");
        assert_eq!(block.host, "other.example");
    }

    #[test]
    fn blocked_rule_takes_precedence_over_allowlist() {
        let policy = policy(&["ads.example.com"], &["example.com"]);
        assert!(evaluate_domain_access(&policy, "example.com").is_ok());
        let block = evaluate_domain_access(&policy, "ads.example.com").unwrap_err();
        assert_eq!(block.rule.as_deref(), Some("ads.example.com"));
        assert_eq!(block.reason, "blocked");
    }

    #[test]
    fn host_matching_is_case_insensitive_for_domains_localhost_and_ips() {
        let policy = policy(&["example.com", "localhost", "192.168.1.10"], &[]);
        for host in [
            "EXAMPLE.COM",
            "Example.Com.",
            "Sub.Example.COM.",
            "Example.com:8080",
            "LOCALHOST",
            "localhost:3000",
            "192.168.1.10",
        ] {
            assert!(
                evaluate_domain_access(&policy, host).is_err(),
                "{host} should be blocked"
            );
        }
        assert_eq!(
            normalize_host("HTTPS://Example.COM.:443/path?q=1").as_deref(),
            Some("example.com")
        );
        assert_eq!(
            normalize_host("LOCALHOST:8080").as_deref(),
            Some("localhost")
        );
        assert_eq!(
            normalize_host(" 192.168.1.10 ").as_deref(),
            Some("192.168.1.10")
        );
    }
}
