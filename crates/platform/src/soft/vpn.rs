#[cfg(target_os = "macos")]
pub const PAGE: &str = "x-apple.systempreferences:com.apple.Network-Settings.extension";
#[cfg(not(target_os = "macos"))]
pub const PAGE: &str = "gnome-control-center network";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vpn {
    pub name: String,
    pub connected: bool,
}

fn parse_scutil(output: &str) -> Vec<Vpn> {
    let mut out = Vec::new();
    for line in output.lines() {
        let Some(open) = line.rfind('"') else {
            continue;
        };
        let Some(close) = line[..open].rfind('"') else {
            continue;
        };
        let name = line[close + 1..open].to_string();
        if name.is_empty() {
            continue;
        }
        out.push(Vpn { name, connected: line.contains("(Connected)") });
    }
    out
}

fn parse_nmcli(output: &str) -> Vec<Vpn> {
    let mut out = Vec::new();
    for line in output.lines() {
        let parts = crate::soft::common::split_nmcli_fields(line);
        let Some(name) = parts.first() else {
            continue;
        };
        let Some(kind) = parts.get(1) else {
            continue;
        };
        let active = parts.get(2).map_or("", String::as_str);
        if ["vpn", "wireguard"].contains(&kind.as_str()) && !name.is_empty() {
            out.push(Vpn { name: name.clone(), connected: active == "yes" });
        }
    }
    out
}

pub fn list() -> Vec<Vpn> {
    if cfg!(target_os = "macos") {
        crate::soft::common::output("scutil", &["--nc", "list"]).map_or_else(Vec::new, |output| parse_scutil(&output))
    } else {
        crate::soft::common::output("nmcli", &["-t", "-f", "NAME,TYPE,ACTIVE", "connection", "show"]).map_or_else(Vec::new, |output| parse_nmcli(&output))
    }
}

pub fn switch(name: &str, on: bool) -> bool {
    if name.is_empty() {
        return false;
    }
    if cfg!(target_os = "macos") {
        crate::soft::common::output("scutil", &["--nc", if on { "start" } else { "stop" }, name]).is_some()
    } else {
        crate::soft::common::output("nmcli", &["connection", if on { "up" } else { "down" }, name]).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_outputs_are_parsed() {
        let scutil = "* (Connected)     ABC123 PPP --> com.example.vpn \"Work VPN\" [VPN]\n  (Disconnected)  DEF456 PPP --> com.example.other \"Home\" [VPN]\n";
        assert_eq!(parse_scutil(scutil), vec![Vpn { name: "Work VPN".into(), connected: true }, Vpn { name: "Home".into(), connected: false }]);
        let nmcli = "Work VPN:vpn:yes\nWired:802-3-ethernet:yes\nHome:wireguard:no\n";
        assert_eq!(parse_nmcli(nmcli), vec![Vpn { name: "Work VPN".into(), connected: true }, Vpn { name: "Home".into(), connected: false }]);
    }
}
