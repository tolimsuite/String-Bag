use crate::vpn::{self, Vpn};
use crate::Post;
#[cfg(target_os = "macos")]
use serde_json::Value;
pub use smooth_core::bluetooth::Bluetooth;
#[cfg(target_os = "macos")]
use smooth_core::bluetooth::DeviceKind;
use std::collections::HashSet;
use std::sync::mpsc::{channel, Sender};
use std::time::Instant;
use sysinfo::Networks;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Wifi {
    pub ssid: String,
    pub signal: u32,
    pub secure: bool,
    pub known: bool,
    pub connected: bool,
    pub profile: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Asked {
    pub device: u128,
    pub connect: bool,
    pub failed: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Net {
    pub online: bool,
    pub name: String,
    pub wireless: bool,
    pub bars: u8,
    pub wifi: Option<bool>,
    pub bluetooth: Option<bool>,
    pub airplane: Option<bool>,
    pub flight: bool,
    pub hotspot: Option<bool>,
    pub vpns: Vec<Vpn>,
    pub dialing: Option<(String, bool)>,
    pub networks: Vec<Wifi>,
    pub scanning: bool,
    pub blocked: bool,
    pub joining: Option<String>,
    pub failed: Option<String>,
    pub devices: Vec<Bluetooth>,
    pub asked: Vec<Asked>,
    pub switched: u32,
}

impl Net {
    pub fn keep_switches(&mut self, shown: &Net) {
        (self.wifi, self.bluetooth) = (shown.wifi, shown.bluetooth);
        (self.airplane, self.hotspot) = (shown.airplane, shown.hotspot);
    }

    pub fn asked(&self, d: &Bluetooth) -> Option<Asked> {
        self.asked.iter().find(|a| a.device == d.container).copied()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Watch {
    pub hotspot: bool,
    pub vpn: bool,
}

#[derive(Clone, Debug)]
pub enum Cmd {
    Refresh,
    Scan,
    Scanned(Instant),
    Devices,
    WatchDevices(bool),
    WifiPower(bool),
    BluetoothPower(bool),
    Airplane(bool),
    Hotspot(bool),
    Vpn(String, bool),
    Dialed(String, bool),
    Watch(Watch),
    Ask(u128, bool),
    Asked(u128, bool, u8),
    Connect(String, Option<String>),
    Check(String, u8, bool, u32),
    Disconnect,
    Forget(String),
}

#[cfg(target_os = "macos")]
fn parse_wifi_device(output: &str) -> Option<String> {
    let mut lines = output.lines();
    while let Some(line) = lines.next() {
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("hardware port:") && (lower.contains("wi-fi") || lower.contains("airport")) {
            if let Some((_, device)) = lines.next().and_then(|next| next.split_once("Device:")) {
                let device = device.trim();
                if !device.is_empty() {
                    return Some(device.to_string());
                }
            }
        }
    }
    None
}

#[cfg(target_os = "macos")]
fn parse_airport_power(output: &str) -> Option<bool> {
    let value = output.lines().rev().find_map(|line| line.split_once(':').map(|(_, value)| value.trim()))?;
    match value.to_ascii_lowercase().as_str() {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}

#[cfg(target_os = "macos")]
fn valid_ssid(ssid: &str) -> bool {
    let trimmed = ssid.trim();
    !trimmed.is_empty() && !trimmed.to_ascii_lowercase().contains("<redacted>")
}

#[cfg(target_os = "macos")]
fn parse_airport_network(output: &str) -> Option<String> {
    for line in output.lines() {
        let line = line.trim();
        for prefix in ["Current Wi-Fi Network:", "Current AirPort Network:"] {
            if let Some(rest) = line.strip_prefix(prefix) {
                let name = rest.trim();
                return valid_ssid(name).then(|| name.to_string());
            }
        }
    }
    None
}

#[cfg(target_os = "macos")]
fn parse_preferred_networks(output: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for line in output.lines() {
        let line = line.trim();
        if line.is_empty() || line.to_ascii_lowercase().starts_with("preferred networks on") {
            continue;
        }
        if valid_ssid(line) && seen.insert(line.to_string()) {
            out.push(line.to_string());
        }
    }
    out
}

#[cfg(target_os = "macos")]
#[derive(Clone, Debug, PartialEq)]
struct MacWifiNetwork {
    ssid: String,
    signal: u32,
    secure: bool,
}

#[cfg(target_os = "macos")]
#[derive(Clone, Debug, PartialEq, Default)]
struct AirportReport {
    has_current: bool,
    current_name: Option<String>,
    current_signal: u32,
    current_secure: bool,
    visible: Vec<MacWifiNetwork>,
}

#[cfg(target_os = "macos")]
fn parse_signal_dbm(text: &str) -> Option<i32> {
    let before = text.split("dBm").next()?.trim();
    before.split_whitespace().last()?.parse::<i32>().ok()
}

#[cfg(target_os = "macos")]
fn signal_percent(text: &str) -> u32 {
    parse_signal_dbm(text).map_or(0, |dbm| ((dbm + 100).clamp(0, 50) * 2) as u32)
}

#[cfg(target_os = "macos")]
fn security_secure(mode: &str) -> bool {
    let lower = mode.to_ascii_lowercase();
    !(lower.is_empty() || lower.contains("none") || lower.contains("open") || lower.contains("unknown"))
}

#[cfg(target_os = "macos")]
fn parse_spairport(json: &str, device: &str) -> Option<AirportReport> {
    let root: Value = serde_json::from_str(json).ok()?;
    let data = root.get("SPAirPortDataType")?.as_array()?;
    let mut chosen: Option<&Value> = None;
    let mut fallback: Option<&Value> = None;
    for item in data {
        let Some(interfaces) = item.get("spairport_airport_interfaces").and_then(Value::as_array) else {
            continue;
        };
        for iface in interfaces {
            let name = iface.get("_name").and_then(Value::as_str);
            if name == Some(device) {
                chosen = Some(iface);
                break;
            }
            let is_en = name.is_some_and(|name| name.starts_with("en"));
            let fallback_en = fallback.and_then(|value| value.get("_name")).and_then(Value::as_str).is_some_and(|name| name.starts_with("en"));
            if fallback.is_none() || (is_en && !fallback_en) {
                fallback = Some(iface);
            }
        }
        if chosen.is_some() {
            break;
        }
    }
    let iface = chosen.or(fallback)?;
    let mut report = AirportReport::default();
    if let Some(current) = iface.get("spairport_current_network_information").and_then(Value::as_object).filter(|current| !current.is_empty()) {
        report.has_current = true;
        report.current_name = current.get("_name").and_then(Value::as_str).filter(|ssid| valid_ssid(ssid)).map(str::to_string);
        report.current_signal = current.get("spairport_signal_noise").and_then(Value::as_str).map(signal_percent).unwrap_or(0);
        report.current_secure = current.get("spairport_security_mode").and_then(Value::as_str).is_some_and(security_secure);
    }
    if let Some(visible) = iface.get("spairport_airport_other_local_wireless_networks").and_then(Value::as_array) {
        for item in visible {
            let Some(object) = item.as_object() else {
                continue;
            };
            let Some(ssid) = object.get("_name").and_then(Value::as_str).filter(|ssid| valid_ssid(ssid)) else {
                continue;
            };
            report.visible.push(MacWifiNetwork {
                ssid: ssid.to_string(),
                signal: object.get("spairport_signal_noise").and_then(Value::as_str).map(signal_percent).unwrap_or(0),
                secure: object.get("spairport_security_mode").and_then(Value::as_str).is_some_and(security_secure),
            });
        }
    }
    Some(report)
}

#[cfg(target_os = "macos")]
fn combine_wifi(report: Option<AirportReport>, current_name: Option<&str>, preferred: &[String]) -> Vec<Wifi> {
    fn merge(list: &mut Vec<Wifi>, ssid: &str, signal: u32, secure: bool, known: bool, connected: bool) {
        if let Some(existing) = list.iter_mut().find(|network| network.ssid == ssid) {
            existing.signal = existing.signal.max(signal);
            existing.secure |= secure;
            existing.known |= known;
            existing.connected |= connected;
        } else {
            list.push(Wifi { ssid: ssid.to_string(), signal, secure, known, connected, profile: String::new() });
        }
    }
    let report = report.unwrap_or_default();
    let mut list = Vec::new();
    if let Some(ssid) = report.current_name.as_deref().or_else(|| current_name.filter(|name| valid_ssid(name))) {
        merge(&mut list, ssid, report.current_signal, report.current_secure, false, true);
    }
    for network in &report.visible {
        merge(&mut list, &network.ssid, network.signal, network.secure, false, false);
    }
    for ssid in preferred {
        if valid_ssid(ssid) {
            merge(&mut list, ssid, 0, false, true, false);
        }
    }
    list.sort_by(|a, b| b.connected.cmp(&a.connected).then(b.signal.cmp(&a.signal)).then(a.ssid.cmp(&b.ssid)));
    list
}

#[cfg(target_os = "macos")]
fn mac_wifi_scan(device: &str) -> (Option<String>, u32, Vec<Wifi>) {
    let output = |program: &str, args: &[&str]| crate::soft::common::output(program, args);
    let report = output("system_profiler", &["SPAirPortDataType", "-json"]).and_then(|text| parse_spairport(&text, device));
    let current = output("networksetup", &["-getairportnetwork", device]).and_then(|text| parse_airport_network(&text));
    let preferred = output("networksetup", &["-listpreferredwirelessnetworks", device]).map(|text| parse_preferred_networks(&text)).unwrap_or_default();
    let ssid = report.as_ref().and_then(|report| report.current_name.clone()).or(current);
    let signal = report.as_ref().filter(|report| report.has_current).map_or(0, |report| report.current_signal);
    let networks = combine_wifi(report, ssid.as_deref(), &preferred);
    (ssid, signal, networks)
}

#[cfg(target_os = "macos")]
struct MacWifiState {
    power: Option<bool>,
    ssid: Option<String>,
    signal: u32,
    networks: Vec<Wifi>,
}

#[cfg(target_os = "macos")]
fn mac_wifi_state(device: Option<&str>) -> MacWifiState {
    let Some(device) = device else {
        return MacWifiState { power: None, ssid: None, signal: 0, networks: Vec::new() };
    };
    let power = crate::soft::common::output("networksetup", &["-getairportpower", device]).and_then(|text| parse_airport_power(&text));
    let (ssid, signal, networks) = mac_wifi_scan(device);
    MacWifiState { power, ssid, signal, networks }
}

#[cfg(target_os = "macos")]
#[derive(Clone, Debug, PartialEq, Default)]
struct BluetoothReport {
    powered: Option<bool>,
    devices: Vec<Bluetooth>,
}

#[cfg(target_os = "macos")]
fn parse_on_off(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "attrib_on" | "on" | "yes" | "true" | "attrib_yes" => Some(true),
        "attrib_off" | "off" | "no" | "false" | "attrib_no" => Some(false),
        _ => None,
    }
}

#[cfg(target_os = "macos")]
fn bluetooth_kind(minor: Option<&str>, major: Option<&str>, kind: Option<&str>) -> DeviceKind {
    let all = [minor, major, kind].into_iter().flatten().map(str::to_ascii_lowercase).collect::<Vec<_>>().join(" ");
    if all.contains("headphone") || all.contains("headset") || all.contains("earphone") || all.contains("earbud") {
        DeviceKind::Headphones
    } else if all.contains("speaker") {
        DeviceKind::Speaker
    } else if all.contains("keyboard") {
        DeviceKind::Keyboard
    } else if all.contains("mouse") || all.contains("trackpad") {
        DeviceKind::Mouse
    } else if all.contains("game") || all.contains("controller") || all.contains("joystick") {
        DeviceKind::Gamepad
    } else if all.contains("phone") {
        DeviceKind::Phone
    } else {
        DeviceKind::Other
    }
}

#[cfg(target_os = "macos")]
fn battery_from_number(value: f64) -> Option<u8> {
    if !value.is_finite() || value < 0.0 {
        return None;
    }
    let percent = if value > 0.0 && value < 1.0 { (value * 100.0).round() } else { value.round() };
    (percent <= 100.0).then_some(percent as u8)
}

#[cfg(target_os = "macos")]
fn battery_percent(value: &Value) -> Option<u8> {
    match value {
        Value::Number(number) => number.as_f64().and_then(battery_from_number),
        Value::String(text) => text.trim().trim_end_matches('%').trim().parse::<f64>().ok().and_then(battery_from_number),
        _ => None,
    }
}

#[cfg(target_os = "macos")]
fn device_battery(object: &serde_json::Map<String, Value>) -> Option<u8> {
    let mut percents = Vec::new();
    for (key, value) in object {
        let lower = key.to_ascii_lowercase();
        if lower.starts_with("device_batterylevel") || matches!(lower.as_str(), "battery level" | "battery percent" | "battery_level") {
            if let Some(percent) = battery_percent(value) {
                percents.push(percent);
            }
        }
    }
    percents.into_iter().min()
}

#[cfg(target_os = "macos")]
fn bluetooth_id(address: &str, name: &str) -> u128 {
    let hex: String = address.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if let Ok(id) = u128::from_str_radix(&hex, 16) {
        if id != 0 {
            return id;
        }
    }
    let mut hash: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    for byte in name.bytes() {
        hash ^= u128::from(byte);
        hash = hash.wrapping_mul(0x0000_0000_0100_0000_0000_0000_0000_013b);
    }
    if hash == 0 {
        1
    } else {
        hash
    }
}

#[cfg(target_os = "macos")]
fn device_connected_value(object: &serde_json::Map<String, Value>) -> Option<bool> {
    for key in ["device_connected", "attrib_connected", "Connected", "connected"] {
        match object.get(key) {
            Some(Value::Bool(value)) => return Some(*value),
            Some(Value::String(text)) => {
                if let Some(value) = parse_on_off(text) {
                    return Some(value);
                }
            }
            _ => {}
        }
    }
    None
}

#[cfg(target_os = "macos")]
fn parse_bluetooth_device(object: &serde_json::Map<String, Value>, fallback_connected: bool, fallback_name: Option<&str>) -> Option<Bluetooth> {
    let name = object.get("_name").and_then(Value::as_str).or(fallback_name).map(str::trim).filter(|name| !name.is_empty() && !name.to_ascii_lowercase().contains("<redacted>"))?.to_string();
    let connected = device_connected_value(object).unwrap_or(fallback_connected);
    let minor = object.get("device_minorType").and_then(Value::as_str);
    let major = object.get("device_majorType").and_then(Value::as_str);
    let kind = bluetooth_kind(minor, major, object.get("device_type").and_then(Value::as_str));
    let address = object.get("device_address").or_else(|| object.get("Address")).and_then(Value::as_str).unwrap_or("");
    let container = bluetooth_id(address, &name);
    Some(Bluetooth { name, connected, battery: device_battery(object), kind, container, audio: false })
}

#[cfg(target_os = "macos")]
fn merge_bluetooth(devices: &mut Vec<Bluetooth>, device: Bluetooth) {
    if let Some(existing) = devices.iter_mut().find(|existing| existing.container == device.container) {
        existing.connected |= device.connected;
        if existing.battery.is_none() {
            existing.battery = device.battery;
        }
        if existing.kind == DeviceKind::Other {
            existing.kind = device.kind;
        }
    } else {
        devices.push(device);
    }
}

#[cfg(target_os = "macos")]
fn parse_bluetooth(json: &str) -> Option<BluetoothReport> {
    let root: Value = serde_json::from_str(json).ok()?;
    let items = root.get("SPBluetoothDataType")?.as_array()?;
    let mut report = BluetoothReport::default();
    let mut devices = Vec::new();
    for item in items {
        let Some(object) = item.as_object() else {
            continue;
        };
        if report.powered.is_none() {
            report.powered = object
                .get("controller_properties")
                .and_then(Value::as_object)
                .and_then(|properties| properties.get("controller_state"))
                .and_then(Value::as_str)
                .and_then(parse_on_off)
                .or_else(|| object.get("controller_state").and_then(Value::as_str).and_then(parse_on_off));
        }
        for (key, connected) in [("device_connected", true), ("device_not_connected", false)] {
            if let Some(list) = object.get(key).and_then(Value::as_array) {
                for entry in list {
                    if let Some(entry) = entry.as_object() {
                        if let Some(device) = parse_bluetooth_device(entry, connected, None) {
                            merge_bluetooth(&mut devices, device);
                        }
                    }
                }
            }
        }
        for (key, value) in object {
            if key.starts_with("Devices") {
                if let Some(map) = value.as_object() {
                    for (name, entry) in map {
                        if let Some(entry) = entry.as_object() {
                            if let Some(device) = parse_bluetooth_device(entry, false, Some(name)) {
                                merge_bluetooth(&mut devices, device);
                            }
                        }
                    }
                }
            }
        }
    }
    devices.sort_by(|a, b| b.connected.cmp(&a.connected).then(a.name.cmp(&b.name)));
    report.devices = devices;
    Some(report)
}

#[cfg(target_os = "macos")]
fn bluetooth_report() -> Option<BluetoothReport> {
    crate::soft::common::output("system_profiler", &["SPBluetoothDataType", "-json"]).and_then(|text| parse_bluetooth(&text))
}

fn wifi_device() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let output = crate::soft::common::output("networksetup", &["-listallhardwareports"])?;
        parse_wifi_device(&output)
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

fn scan_wifi() -> Vec<Wifi> {
    #[cfg(target_os = "macos")]
    {
        let Some(device) = wifi_device() else {
            return Vec::new();
        };
        mac_wifi_scan(&device).2
    }
    #[cfg(not(target_os = "macos"))]
    {
        let Some(output) = crate::soft::common::output("nmcli", &["-t", "-f", "SSID,SIGNAL,SECURITY,IN-USE", "device", "wifi", "list"]) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        for line in output.lines() {
            let parts = crate::soft::common::split_nmcli_fields(line);
            if parts.len() < 4 {
                continue;
            }
            let ssid = parts[0].clone();
            if ssid.is_empty() || !seen.insert(ssid.clone()) {
                continue;
            }
            let signal = parts[1].parse::<u32>().unwrap_or(0).min(100);
            let secure = !parts[2].is_empty() && parts[2] != "--";
            let connected = parts.last().is_some_and(|p| p.trim() == "*");
            out.push(Wifi { ssid, signal, secure, known: connected, connected, profile: String::new() });
        }
        out.sort_by(|a, b| b.connected.cmp(&a.connected).then(b.signal.cmp(&a.signal)).then(a.ssid.cmp(&b.ssid)));
        out
    }
}

#[cfg(target_os = "macos")]
fn signal_bars(signal: u32) -> u8 {
    ((signal / 25).clamp(1, 4)) as u8
}

fn current_net() -> Net {
    let mut usable = Vec::new();
    if let Ok(networks) = Networks::new_with_refreshed_list() {
        for (interface, data) in &networks {
            let interface = interface.to_string_lossy();
            if interface.starts_with("lo") {
                continue;
            }
            let usable_ip = data.ip_networks().iter().any(|n| !n.addr.is_loopback() && !n.addr.is_unspecified());
            if usable_ip && !usable.contains(&interface.to_string()) {
                usable.push(interface.into_owned());
            }
        }
    }
    usable.sort();
    let device = wifi_device();
    let wifi_usable = device.as_ref().is_some_and(|device| usable.contains(device));
    let chosen = if wifi_usable { device.clone() } else { usable.first().cloned() };
    let online = chosen.is_some();
    let mut net = Net {
        online,
        name: chosen.unwrap_or_default(),
        wireless: wifi_usable,
        bars: if online {
            if wifi_usable {
                3
            } else {
                4
            }
        } else {
            0
        },
        vpns: vpn::list(),
        ..Net::default()
    };
    #[cfg(target_os = "macos")]
    {
        let wifi = mac_wifi_state(device.as_deref());
        net.wifi = wifi.power;
        if wifi_usable {
            if let Some(ssid) = wifi.ssid {
                net.name = ssid;
            }
            if online {
                net.bars = if wifi.signal > 0 { signal_bars(wifi.signal) } else { 3 };
            }
        }
        net.networks = wifi.networks;
        net.bluetooth = bluetooth_report().and_then(|report| report.powered);
    }
    #[cfg(not(target_os = "macos"))]
    {
        net.wifi = crate::soft::common::output("nmcli", &["radio", "wifi"]).map(|_| true);
        net.bluetooth = None;
    }
    net
}

fn set_wifi(on: bool) -> bool {
    #[cfg(target_os = "macos")]
    {
        let Some(device) = wifi_device() else {
            return false;
        };
        crate::soft::common::output("networksetup", &["-setairportpower", &device, if on { "on" } else { "off" }]).is_some()
    }
    #[cfg(not(target_os = "macos"))]
    {
        crate::soft::common::output("nmcli", &["radio", "wifi", if on { "on" } else { "off" }]).is_some()
    }
}

fn set_bluetooth(on: bool) -> bool {
    #[cfg(target_os = "macos")]
    {
        let value = if on { "1" } else { "0" };
        crate::soft::common::output("blueutil", &["-p", value]).is_some()
    }
    #[cfg(not(target_os = "macos"))]
    {
        crate::soft::common::output("rfkill", &[if on { "unblock" } else { "block" }, "bluetooth"]).is_some()
    }
}

fn connect_wifi(ssid: &str, password: Option<&str>) -> bool {
    if ssid.is_empty() {
        return false;
    }
    #[cfg(target_os = "macos")]
    {
        let Some(device) = wifi_device() else {
            return false;
        };
        let mut args = vec!["-setairportnetwork", device.as_str(), ssid];
        if let Some(password) = password.filter(|p| !p.is_empty()) {
            args.push(password);
        }
        crate::soft::common::output("networksetup", &args).is_some()
    }
    #[cfg(not(target_os = "macos"))]
    {
        let mut args = vec!["device", "wifi", "connect", ssid];
        if let Some(password) = password.filter(|p| !p.is_empty()) {
            args.extend(["password", password]);
        }
        crate::soft::common::output("nmcli", &args).is_some()
    }
}

fn forget_wifi(ssid: &str) -> bool {
    if ssid.is_empty() {
        return false;
    }
    #[cfg(target_os = "macos")]
    {
        let Some(device) = wifi_device() else {
            return false;
        };
        crate::soft::common::output("networksetup", &["-removepreferredwirelessnetwork", &device, ssid]).is_some()
    }
    #[cfg(not(target_os = "macos"))]
    {
        crate::soft::common::output("nmcli", &["connection", "delete", "id", ssid]).is_some()
    }
}

fn disconnect_wifi() -> bool {
    #[cfg(target_os = "macos")]
    {
        let Some(device) = wifi_device() else {
            return false;
        };
        crate::soft::common::output("networksetup", &["-setairportpower", &device, "off"]).is_some()
    }
    #[cfg(not(target_os = "macos"))]
    {
        crate::soft::common::output("nmcli", &["device", "disconnect", "ifname", "wlan0"]).is_some()
    }
}

fn refresh_devices(state: &mut Net) {
    #[cfg(target_os = "macos")]
    {
        match bluetooth_report() {
            Some(report) => {
                if let Some(powered) = report.powered {
                    state.bluetooth = Some(powered);
                }
                state.devices = report.devices;
            }
            None => state.devices = Vec::new(),
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        state.devices = Vec::new();
    }
}

pub fn start(post: Post<Net>, changed: Post<()>) -> Sender<Cmd> {
    let (tx, rx) = channel();
    crate::util::thread("network", move || {
        let mut state = current_net();
        let mut watch = Watch::default();
        post(state.clone());
        loop {
            let command = if watch.vpn {
                match rx.recv_timeout(std::time::Duration::from_secs(3)) {
                    Ok(command) => Some(command),
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => None,
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                }
            } else {
                match rx.recv() {
                    Ok(command) => Some(command),
                    Err(_) => break,
                }
            };
            let Some(cmd) = command else {
                let vpns = vpn::list();
                if vpns != state.vpns {
                    state.vpns = vpns;
                    post(state.clone());
                }
                continue;
            };
            match cmd {
                Cmd::Refresh => {
                    let mut fresh = current_net();
                    fresh.keep_switches(&state);
                    state = fresh;
                }
                Cmd::Scan => {
                    state.scanning = true;
                    post(state.clone());
                    state.networks = scan_wifi();
                    state.scanning = false;
                }
                Cmd::Scanned(_) => {}
                Cmd::Devices => refresh_devices(&mut state),
                Cmd::WatchDevices(on) => {
                    if on {
                        refresh_devices(&mut state);
                    }
                }
                Cmd::Watch(next) => {
                    let was_vpn = watch.vpn;
                    watch = next;
                    if watch.vpn && !was_vpn {
                        state.vpns = vpn::list();
                    }
                }
                Cmd::WifiPower(on) => {
                    let worked = set_wifi(on);
                    if worked {
                        state.wifi = Some(on);
                        state.switched = state.switched.wrapping_add(1);
                        state.online = on && state.online;
                        changed(());
                    }
                }
                Cmd::BluetoothPower(on) => {
                    let worked = set_bluetooth(on);
                    if worked {
                        state.bluetooth = Some(on);
                        state.switched = state.switched.wrapping_add(1);
                        changed(());
                    }
                }
                Cmd::Airplane(on) => {
                    let wifi = set_wifi(!on);
                    let bluetooth = set_bluetooth(!on);
                    if wifi || bluetooth {
                        state.airplane = Some(on);
                        state.flight = on;
                        state.wifi = Some(!on);
                        state.bluetooth = Some(!on);
                        state.switched = state.switched.wrapping_add(1);
                        changed(());
                    }
                }
                Cmd::Hotspot(_) => {}
                Cmd::Vpn(name, on) => {
                    state.dialing = Some((name.clone(), on));
                    post(state.clone());
                    let worked = vpn::switch(&name, on);
                    state.dialing = None;
                    state.vpns = vpn::list();
                    if !worked {
                        state.failed = Some(name);
                    }
                    post(state.clone());
                    continue;
                }
                Cmd::Dialed(_, _) => {}
                Cmd::Ask(device, connect) => {
                    state.asked.retain(|a| a.device != device);
                    state.asked.push(Asked { device, connect, failed: true });
                }
                Cmd::Asked(_, _, _) => {}
                Cmd::Connect(ssid, password) => {
                    state.joining = Some(ssid.clone());
                    post(state.clone());
                    let worked = connect_wifi(&ssid, password.as_deref());
                    state.joining = None;
                    if worked {
                        state.failed = None;
                        state.networks = scan_wifi();
                        changed(());
                    } else {
                        state.failed = Some(ssid);
                    }
                }
                Cmd::Check(_, _, _, _) => {}
                Cmd::Disconnect => {
                    let _ = disconnect_wifi();
                    state.networks = Vec::new();
                    state.online = false;
                    changed(());
                }
                Cmd::Forget(ssid) => {
                    let _ = forget_wifi(&ssid);
                    state.networks.retain(|network| network.ssid != ssid);
                }
            }
            post(state.clone());
        }
    });
    tx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_survive_a_stale_reading() {
        let mut old = Net { wifi: Some(true), bluetooth: Some(false), airplane: Some(false), hotspot: None, ..Net::default() };
        let shown = Net { wifi: Some(false), bluetooth: Some(true), airplane: Some(true), hotspot: Some(true), ..Net::default() };
        old.keep_switches(&shown);
        assert_eq!((old.wifi, old.bluetooth, old.airplane, old.hotspot), (Some(false), Some(true), Some(true), Some(true)));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn airport_text_outputs_are_parsed() {
        let ports =
            "Hardware Port: Ethernet Adapter (en3)\nDevice: en3\nEthernet Address: 00:00\n\nHardware Port: Wi-Fi\nDevice: en0\nEthernet Address: aa:bb\n\nHardware Port: Thunderbolt 1\nDevice: en1\n";
        assert_eq!(parse_wifi_device(ports).as_deref(), Some("en0"));
        assert_eq!(parse_wifi_device("Hardware Port: Ethernet\nDevice: en3\n"), None);
        assert_eq!(parse_airport_power("Wi-Fi Power (en0): On"), Some(true));
        assert_eq!(parse_airport_power("AirPort Power (en0): Off"), Some(false));
        assert_eq!(parse_airport_power("unexpected"), None);
        assert_eq!(parse_airport_network("Current Wi-Fi Network: Home Net\n").as_deref(), Some("Home Net"));
        assert_eq!(parse_airport_network("Current AirPort Network: Café\n").as_deref(), Some("Café"));
        assert_eq!(parse_airport_network("You are not associated with an AirPort network.\n"), None);
        assert_eq!(parse_airport_network("Current Wi-Fi Network: <redacted>\n"), None);
        let preferred = "Preferred networks on en0:\n\tHome Net\n\tCafe\n\tHome Net\n\n";
        assert_eq!(parse_preferred_networks(preferred), vec!["Home Net".to_string(), "Cafe".to_string()]);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn spairport_json_is_parsed_and_merged() {
        let json = r#"{
          "SPAirPortDataType": [{
            "spairport_airport_interfaces": [
              {
                "_name": "awdl0",
                "spairport_current_network_information": { "spairport_network_type": "spairport_network_type_station" }
              },
              {
                "_name": "en0",
                "spairport_current_network_information": {
                  "_name": "Home Net",
                  "spairport_security_mode": "spairport_security_mode_wpa3_transition",
                  "spairport_signal_noise": "-55 dBm / -90 dBm"
                },
                "spairport_airport_other_local_wireless_networks": [
                  { "_name": "Cafe", "spairport_security_mode": "spairport_security_mode_none", "spairport_signal_noise": "-70 dBm / -92 dBm" },
                  { "_name": "<redacted>", "spairport_security_mode": "spairport_security_mode_wpa2_personal" },
                  { "_name": "Roam", "spairport_security_mode": "spairport_security_mode_wpa2_personal" }
                ]
              }
            ]
          }]
        }"#;
        let report = parse_spairport(json, "en0").unwrap();
        assert!(report.has_current);
        assert_eq!(report.current_name.as_deref(), Some("Home Net"));
        assert_eq!(report.current_signal, 90);
        assert!(report.current_secure);
        assert_eq!(report.visible.len(), 2);
        assert_eq!(report.visible[0], MacWifiNetwork { ssid: "Cafe".into(), signal: 60, secure: false });
        assert_eq!(report.visible[1], MacWifiNetwork { ssid: "Roam".into(), signal: 0, secure: true });
        let merged = combine_wifi(Some(report), None, &["Home Net".to_string(), "Saved".to_string()]);
        assert_eq!(merged.iter().map(|w| w.ssid.as_str()).collect::<Vec<_>>(), vec!["Home Net", "Cafe", "Roam", "Saved"]);
        assert_eq!((merged[0].connected, merged[0].known, merged[0].signal, merged[0].secure), (true, true, 90, true));
        assert_eq!((merged[2].connected, merged[2].known, merged[2].signal, merged[2].secure), (false, false, 0, true));
        assert_eq!((merged[3].connected, merged[3].known, merged[3].signal), (false, true, 0));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn signal_percent_and_bars_are_bounded() {
        assert_eq!((signal_percent("-30 dBm / -90 dBm"), signal_percent("-70 dBm / -90 dBm"), signal_percent("-120 dBm / -90 dBm")), (100, 60, 0));
        assert_eq!(signal_percent("not a signal"), 0);
        assert_eq!([signal_bars(1), signal_bars(25), signal_bars(50), signal_bars(75), signal_bars(100)], [1, 1, 2, 3, 4]);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn bluetooth_json_is_parsed() {
        let json = r#"{
          "SPBluetoothDataType": [{
            "controller_properties": { "controller_state": "attrib_on" },
            "device_connected": [
              {
                "_name": "AirPods Pro",
                "device_address": "AA:BB:CC:DD:EE:FF",
                "device_minorType": "Headphones",
                "device_majorType": "Audio",
                "device_batteryLevelLeft": "96%",
                "device_batteryLevelRight": "80%",
                "device_batteryLevelCase": "63%"
              }
            ],
            "device_not_connected": [
              {
                "_name": "Magic Keyboard",
                "device_address": "11:22:33:44:55:66",
                "device_minorType": "Keyboard",
                "device_majorType": "Peripheral"
              }
            ]
          }, {
            "Devices (Paired, Configured, etc.)": {
              "Old Mouse": {
                "device_address": "12:34:56:78:9A:BC",
                "device_minorType": "Mouse",
                "Connected": "No",
                "device_batteryLevel": "0.42"
              }
            }
          }]
        }"#;
        let report = parse_bluetooth(json).unwrap();
        assert_eq!(report.powered, Some(true));
        assert_eq!(report.devices.len(), 3);
        let airpods = &report.devices[0];
        assert_eq!((airpods.name.as_str(), airpods.connected, airpods.battery, airpods.kind), ("AirPods Pro", true, Some(63), DeviceKind::Headphones));
        assert_eq!(airpods.container, 0xAABBCCDDEEFF);
        assert!(!airpods.audio);
        let keyboard = &report.devices[1];
        assert_eq!((keyboard.name.as_str(), keyboard.connected, keyboard.battery, keyboard.kind), ("Magic Keyboard", false, None, DeviceKind::Keyboard));
        let mouse = &report.devices[2];
        assert_eq!((mouse.name.as_str(), mouse.connected, mouse.battery, mouse.kind), ("Old Mouse", false, Some(42), DeviceKind::Mouse));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn malformed_bluetooth_json_is_rejected() {
        assert_eq!(parse_bluetooth("not json"), None);
        assert_eq!(parse_bluetooth("{}"), None);
        let report = parse_bluetooth(r#"{"SPBluetoothDataType":[{"controller_properties":{"controller_state":"attrib_off"}}]}"#).unwrap();
        assert_eq!((report.powered, report.devices.len()), (Some(false), 0));
    }
}
