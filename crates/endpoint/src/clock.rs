use chrono::{DateTime, SecondsFormat, Utc};

pub(crate) fn now_rfc3339() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

pub(crate) fn from_unix_millis(millis: u64) -> Option<String> {
    let millis = i64::try_from(millis).ok()?;
    DateTime::<Utc>::from_timestamp_millis(millis)
        .map(|value| value.to_rfc3339_opts(SecondsFormat::Millis, true))
}

pub(crate) fn unix_millis_now() -> u64 {
    let millis = Utc::now().timestamp_millis();
    u64::try_from(millis).unwrap_or(0)
}
