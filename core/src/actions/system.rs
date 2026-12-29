use serde::{Deserialize, Serialize};

use hive::platform::{platform_name, platform_supported};
use hive::vendor::{VendorVersions, versions as vendor_versions};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemInfo {
    pub app_version: String,
    pub platform: String,
    pub platform_supported: bool,
    pub vendor: VendorVersions,
}

pub fn system_info_impl() -> SystemInfo {
    SystemInfo {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        platform: platform_name().to_string(),
        platform_supported: platform_supported(),
        vendor: vendor_versions(),
    }
}

#[tauri::command]
pub fn system_info() -> SystemInfo {
    system_info_impl()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_info_reports_platform_and_vendor_versions() {
        let info = system_info_impl();
        assert_eq!(info.app_version, env!("CARGO_PKG_VERSION"));
        assert_eq!(info.platform, platform_name());
        assert_eq!(info.platform_supported, platform_supported());
        assert!(!info.vendor.nest.is_empty());
        assert!(!info.vendor.trochilus.is_empty());
        assert!(!info.vendor.queen.is_empty());
        let json = serde_json::to_value(&info).unwrap();
        assert_eq!(json["platform"], info.platform);
    }
}
