use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use hive::transport::socket::{
    KeepAliveConfig, SocketOptions, SocketReport, apply_socket_options, inspect_socket, tcp_connect,
};

fn preset_options(preset: &str) -> Result<SocketOptions, String> {
    match preset {
        "default" => Ok(SocketOptions::default()),
        "low_latency" => Ok(SocketOptions::low_latency()),
        "throughput" => Ok(SocketOptions::throughput(65_536, 65_536)),
        "custom" => Ok(SocketOptions {
            nodelay: true,
            recv_buffer_size: Some(65_536),
            send_buffer_size: Some(65_536),
            keepalive: Some(KeepAliveConfig {
                idle: Duration::from_secs(30),
                interval: Duration::from_secs(5),
                retries: Some(3),
            }),
            ttl: Some(64),
        }),
        other => Err(format!(
            "未知 socket 预设 `{other}`（可选 default / low_latency / throughput / custom）"
        )),
    }
}

pub fn socket_demo_impl(preset: &str) -> Result<SocketReport, String> {
    let options = preset_options(preset)?;
    let listener =
        TcpListener::bind(("127.0.0.1", 0)).map_err(|e| format!("绑定回环端口失败: {e}"))?;
    let addr = listener
        .local_addr()
        .map_err(|e| format!("读取监听地址失败: {e}"))?;
    let server = thread::spawn(move || -> std::io::Result<()> {
        let (mut stream, _) = listener.accept()?;
        let mut buf = [0u8; 4];
        stream.read_exact(&mut buf)?;
        stream.write_all(&buf)?;
        stream.flush()
    });

    let mut client = tcp_connect(addr, Duration::from_secs(2), &options)
        .map_err(|e| format!("建立 TCP 连接失败: {e}"))?;
    apply_socket_options(&client, &options).map_err(|e| format!("应用 socket 选项失败: {e}"))?;
    let report = inspect_socket(&client).map_err(|e| format!("读取 socket 参数失败: {e}"))?;

    client
        .set_read_timeout(Some(Duration::from_secs(2)))
        .map_err(|e| format!("设置读超时失败: {e}"))?;
    client
        .write_all(b"ping")
        .map_err(|e| format!("写入回环数据失败: {e}"))?;
    let mut echoed = [0u8; 4];
    client
        .read_exact(&mut echoed)
        .map_err(|e| format!("读取回环回显失败: {e}"))?;
    if &echoed != b"ping" {
        return Err("回环回显内容不一致".into());
    }
    match server.join() {
        Ok(Ok(())) => {}
        Ok(Err(e)) => return Err(format!("回环服务端失败: {e}")),
        Err(_) => return Err("回环服务端线程异常退出".into()),
    }
    Ok(report)
}

#[tauri::command]
pub fn socket_demo(preset: Option<String>) -> Result<SocketReport, String> {
    socket_demo_impl(preset.as_deref().unwrap_or("low_latency"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn socket_demo_applies_and_inspects_low_latency_options() {
        let report = socket_demo_impl("low_latency").unwrap();
        assert!(report.nodelay);
        assert!(report.keepalive);
        assert!(report.local_addr.is_some());
        assert!(report.peer_addr.is_some());
        assert!(report.recv_buffer_size > 0);
        assert!(report.send_buffer_size > 0);
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn socket_demo_supports_custom_and_throughput_presets() {
        let custom = socket_demo_impl("custom").unwrap();
        assert!(custom.nodelay);
        assert!(custom.keepalive);
        assert_eq!(custom.ttl, 64);
        assert!(custom.recv_buffer_size >= 65_536, "{custom:?}");
        assert!(custom.send_buffer_size >= 65_536, "{custom:?}");

        let throughput = socket_demo_impl("throughput").unwrap();
        assert!(!throughput.nodelay);
        assert!(throughput.keepalive);
        assert!(throughput.recv_buffer_size >= 65_536, "{throughput:?}");

        let default = socket_demo_impl("default").unwrap();
        assert!(default.nodelay);
        assert!(!default.keepalive);

        assert!(socket_demo_impl("unknown").is_err());
    }
}
