use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BindingKind {
    #[default]
    Unbound,
    Employee,
    Room,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EmployeeRef {
    pub id: String,
    pub employee_number: String,
    pub name: String,
    pub department: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RoomRef {
    pub id: String,
    pub platform: String,
    pub platform_room_id: String,
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EndpointBinding {
    pub kind: BindingKind,
    pub employee: Option<EmployeeRef>,
    pub room: Option<RoomRef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Process,
    Activity,
    Communication,
    Network,
    File,
    Dlp,
    System,
}

impl EventKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Process => "process",
            Self::Activity => "activity",
            Self::Communication => "communication",
            Self::Network => "network",
            Self::File => "file",
            Self::Dlp => "dlp",
            Self::System => "system",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Warning,
    High,
    Critical,
}

impl Severity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EndpointEvent {
    pub event_id: String,
    pub kind: EventKind,
    pub occurred_at: String,
    #[serde(default)]
    pub app_name: Option<String>,
    #[serde(default)]
    pub window_title: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub domain: Option<String>,
    #[serde(default)]
    pub pid: Option<u32>,
    #[serde(default)]
    pub process_name: Option<String>,
    #[serde(default)]
    pub file_path: Option<String>,
    #[serde(default)]
    pub severity: Option<Severity>,
    pub summary: String,
    #[serde(default)]
    pub details: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PermissionStatus {
    pub screen: String,
    pub clipboard: String,
    pub accessibility: String,
    pub browser_history: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteMessage {
    pub id: String,
    pub text: String,
    pub received_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct DomainBlocked {
    pub host: String,
    pub rule: Option<String>,
    pub reason: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EndpointStatus {
    pub running: bool,
    pub configured: bool,
    pub registered: bool,
    pub connected: bool,
    pub server_url: String,
    pub device_uid: String,
    pub device_code: String,
    pub device_name: String,
    pub device_number: Option<String>,
    pub binding: EndpointBinding,
    pub policy: EndpointPolicyView,
    pub policy_revision: u64,
    pub last_sync_at: Option<String>,
    pub last_heartbeat_at: Option<String>,
    pub last_error: Option<String>,
    pub spool_pending: usize,
    pub events_sent: u64,
    pub events_queued: u64,
    pub screenshots_sent: u64,
    pub current_app: Option<String>,
    pub current_window_title: Option<String>,
    pub current_url: Option<String>,
    pub status_phase: String,
    pub permissions: PermissionStatus,
    pub recording: bool,
    pub recording_id: Option<String>,
    pub last_remote_message: Option<RemoteMessage>,
    pub recent_events: Vec<EndpointEvent>,
    pub auto_launch: bool,
    pub silent_start: bool,
    pub background_mode: bool,
}

pub type EndpointPolicyView = crate::config::EndpointPolicy;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetworkActivityKind {
    Request,
    Dns,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NetworkActivity {
    pub occurred_at_ms: u64,
    pub kind: NetworkActivityKind,
    pub method: Option<String>,
    pub url: Option<String>,
    pub domain: String,
    pub status: Option<u16>,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub elapsed_ms: f64,
    pub ok: bool,
    pub error: Option<String>,
}
