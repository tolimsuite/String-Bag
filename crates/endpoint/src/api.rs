use std::collections::BTreeMap;
use std::io::Read;
use std::time::Duration;

use reqwest::StatusCode;
use reqwest::blocking::{Client, Response};
use serde::{Deserialize, Serialize};

use crate::config::EndpointPolicy;
use crate::error::EndpointError;
use crate::model::{EndpointBinding, EndpointEvent};

pub(crate) const AGENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone)]
pub(crate) enum ApiError {
    Unauthorized { status: u16, code: Option<String> },
    Rejected { status: u16, code: Option<String> },
    Unavailable { status: u16, code: Option<String> },
    Transient(String),
    Protocol(String),
}

impl ApiError {
    pub(crate) fn message(&self, context: &str) -> String {
        match self {
            Self::Unauthorized { status, code } => {
                format!("{context}: HTTP {status} unauthorized{}", code_suffix(code))
            }
            Self::Rejected { status, code } => {
                format!("{context}: HTTP {status} rejected{}", code_suffix(code))
            }
            Self::Unavailable { status, code } => {
                format!(
                    "{context}: HTTP {status} service unavailable{}",
                    code_suffix(code)
                )
            }
            Self::Transient(detail) => format!("{context}: {detail}"),
            Self::Protocol(detail) => format!("{context}: invalid response: {detail}"),
        }
    }

    pub(crate) fn is_unauthorized(&self) -> bool {
        matches!(self, Self::Unauthorized { .. })
    }

    pub(crate) fn is_rejected(&self) -> bool {
        matches!(self, Self::Rejected { .. })
    }
}

fn code_suffix(code: &Option<String>) -> String {
    match code {
        Some(code) => format!(" ({code})"),
        None => String::new(),
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RegisterRequest {
    pub enrollment_token: String,
    pub device_uid: String,
    pub hostname: String,
    pub os: String,
    pub os_version: String,
    pub arch: String,
    pub agent_version: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RegisterResponse {
    pub device_id: String,
    pub device_code: String,
    #[serde(default)]
    pub device_number: Option<String>,
    pub device_token: String,
    pub binding: EndpointBinding,
    pub policy: EndpointPolicy,
    pub policy_revision: u64,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HeartbeatRequest {
    pub agent_version: String,
    pub hostname: String,
    pub os: String,
    pub os_version: String,
    pub arch: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_ip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_app: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_window: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_url: Option<String>,
    pub capture_enabled: bool,
    pub screen_recording: bool,
    pub spool_pending: u32,
    pub permissions: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ControlDevice {
    pub id: String,
    pub device_code: String,
    #[serde(default)]
    pub device_number: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RemoteCommand {
    pub id: String,
    pub command_type: String,
    #[serde(default)]
    pub payload: serde_json::Value,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ControlResponse {
    pub device: ControlDevice,
    pub binding: EndpointBinding,
    pub policy: EndpointPolicy,
    pub policy_revision: u64,
    #[serde(default)]
    pub commands: Vec<RemoteCommand>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CommandResultRequest {
    pub status: String,
    pub result: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EventBatch {
    pub events: Vec<EndpointEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScreenshotRecord {
    pub frame_id: String,
    pub captured_at: String,
    pub kind: String,
    #[serde(default)]
    pub recording_id: Option<String>,
    pub monitor: String,
    pub width: u32,
    pub height: u32,
    pub mime_type: String,
    pub visual_hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_base64: Option<String>,
}

pub(crate) struct AgentApi {
    client: Client,
    base_url: String,
}

impl AgentApi {
    pub(crate) fn new(base_url: &str) -> Result<Self, ApiError> {
        let client = Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .connect_timeout(CONNECT_TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(format!("String-Bag-Endpoint/{AGENT_VERSION}"))
            .build()
            .map_err(|error| ApiError::Protocol(format!("build HTTP client: {error}")))?;
        Ok(Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
        })
    }

    fn endpoint(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }

    pub(crate) fn register(&self, request: &RegisterRequest) -> Result<RegisterResponse, ApiError> {
        let response = self
            .client
            .post(self.endpoint("/agent/register"))
            .json(request)
            .send()
            .map_err(transport_error)?;
        if !response.status().is_success() {
            return Err(classify_response(response));
        }
        let parsed: RegisterResponse = response
            .json()
            .map_err(|error| ApiError::Protocol(format!("register body: {error}")))?;
        validate_register_response(parsed)
    }

    pub(crate) fn heartbeat(
        &self,
        token: &str,
        request: &HeartbeatRequest,
    ) -> Result<(), ApiError> {
        let response = self
            .client
            .post(self.endpoint("/agent/heartbeat"))
            .bearer_auth(token)
            .json(request)
            .send()
            .map_err(transport_error)?;
        expect_success(response)
    }

    pub(crate) fn control(&self, token: &str) -> Result<ControlResponse, ApiError> {
        let response = self
            .client
            .get(self.endpoint("/agent/control"))
            .bearer_auth(token)
            .send()
            .map_err(transport_error)?;
        if !response.status().is_success() {
            return Err(classify_response(response));
        }
        let parsed: ControlResponse = response
            .json()
            .map_err(|error| ApiError::Protocol(format!("control body: {error}")))?;
        validate_control_response(parsed)
    }

    pub(crate) fn send_command_result(
        &self,
        token: &str,
        command_id: &str,
        request: &CommandResultRequest,
    ) -> Result<(), ApiError> {
        if !valid_path_segment(command_id) {
            return Err(ApiError::Protocol(format!(
                "invalid command id: {}",
                command_id.chars().take(32).collect::<String>()
            )));
        }
        let response = self
            .client
            .post(self.endpoint(&format!("/agent/commands/{command_id}/result")))
            .bearer_auth(token)
            .json(request)
            .send()
            .map_err(transport_error)?;
        expect_success(response)
    }

    pub(crate) fn post_events(&self, token: &str, batch: &EventBatch) -> Result<(), ApiError> {
        let response = self
            .client
            .post(self.endpoint("/agent/events"))
            .bearer_auth(token)
            .json(batch)
            .send()
            .map_err(transport_error)?;
        expect_success(response)
    }

    pub(crate) fn post_screenshot(
        &self,
        token: &str,
        screenshot: &ScreenshotRecord,
    ) -> Result<(), ApiError> {
        let response = self
            .client
            .post(self.endpoint("/agent/screenshots"))
            .bearer_auth(token)
            .json(screenshot)
            .send()
            .map_err(transport_error)?;
        expect_success(response)
    }
}

fn expect_success(response: Response) -> Result<(), ApiError> {
    if response.status().is_success() {
        Ok(())
    } else {
        Err(classify_response(response))
    }
}

fn transport_error(error: reqwest::Error) -> ApiError {
    let mut message = error.to_string();
    let mut source = std::error::Error::source(&error);
    while let Some(cause) = source {
        message.push_str(": ");
        message.push_str(&cause.to_string());
        source = cause.source();
    }
    ApiError::Transient(message)
}

fn classify_response(response: Response) -> ApiError {
    let status = response.status();
    let code = read_error_code(response);
    match status {
        StatusCode::UNAUTHORIZED => ApiError::Unauthorized {
            status: status.as_u16(),
            code,
        },
        StatusCode::SERVICE_UNAVAILABLE => ApiError::Unavailable {
            status: status.as_u16(),
            code,
        },
        status if status.is_client_error() => ApiError::Rejected {
            status: status.as_u16(),
            code,
        },
        status => ApiError::Transient(format!(
            "HTTP {} {}",
            status.as_u16(),
            code.map(|value| format!("({value})")).unwrap_or_default()
        )),
    }
}

fn read_error_code(response: Response) -> Option<String> {
    let mut buffer = Vec::new();
    let _ = response.take(4096).read_to_end(&mut buffer);
    let value: serde_json::Value = serde_json::from_slice(&buffer).ok()?;
    let raw = value
        .get("code")
        .and_then(serde_json::Value::as_str)
        .or_else(|| {
            value
                .get("error")
                .and_then(|error| error.get("code"))
                .and_then(serde_json::Value::as_str)
        })
        .or_else(|| value.get("error").and_then(serde_json::Value::as_str))?;
    let sanitized: String = raw
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '-')
        .take(64)
        .collect();
    (!sanitized.is_empty()).then_some(sanitized)
}

fn validate_register_response(
    mut response: RegisterResponse,
) -> Result<RegisterResponse, ApiError> {
    if response.device_id.is_empty() || response.device_id.len() > 128 {
        return Err(ApiError::Protocol(
            "deviceId must be 1..=128 characters".to_string(),
        ));
    }
    if response.device_code.is_empty() || response.device_code.len() > 64 {
        return Err(ApiError::Protocol(
            "deviceCode must be 1..=64 characters".to_string(),
        ));
    }
    if !is_device_token(&response.device_token) {
        return Err(ApiError::Protocol(
            "deviceToken must be 64 lowercase hex characters".to_string(),
        ));
    }
    response.device_number = normalize_optional(response.device_number);
    response.policy = response.policy.normalize();
    response
        .policy
        .validate()
        .map_err(|error: EndpointError| ApiError::Protocol(error.to_string()))?;
    Ok(response)
}

fn validate_control_response(mut response: ControlResponse) -> Result<ControlResponse, ApiError> {
    if response.device.id.is_empty() {
        return Err(ApiError::Protocol("device.id is empty".to_string()));
    }
    for command in &response.commands {
        if !valid_path_segment(&command.id) {
            return Err(ApiError::Protocol(
                "command id must contain only ASCII alphanumeric, '-' or '_'".to_string(),
            ));
        }
        if command.command_type.is_empty() || command.command_type.len() > 64 {
            return Err(ApiError::Protocol(
                "commandType must be 1..=64 characters".to_string(),
            ));
        }
    }
    response.device.device_number = normalize_optional(response.device.device_number);
    response.policy = response.policy.normalize();
    response
        .policy
        .validate()
        .map_err(|error: EndpointError| ApiError::Protocol(error.to_string()))?;
    Ok(response)
}

fn normalize_optional(value: Option<String>) -> Option<String> {
    value
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
}

fn is_device_token(token: &str) -> bool {
    token.len() == 64
        && token
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

fn valid_path_segment(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}
