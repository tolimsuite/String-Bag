pub mod sys;

pub mod core;

pub mod tokio_rt;

pub use tokio_rt::{
    KcpListener, KcpSessionConfig, KcpStream, KcpTokioError, KcpTokioResult, KcpTransport,
    KcpUdpTransport, bind_udp_socket_pair,
};

pub use core::{Kcp, KcpConfig, KcpError, KcpResult};

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::time::Duration;

    fn queue() -> Rc<RefCell<Vec<Vec<u8>>>> {
        Rc::new(RefCell::new(Vec::new()))
    }

    #[test]
    fn config_presets_and_core_loopback() {
        assert_eq!(KcpConfig::default().mtu, 1400);
        assert_eq!(KcpConfig::fast().interval, 10);
        assert_eq!(KcpConfig::normal().snd_wnd, 64);
        assert_eq!(KcpConfig::fast().max_fragments, sys::IKCP_DEFAULT_MAX_FRAG);
        assert_eq!(KcpSessionConfig::fast().kcp_config.interval, 10);

        let alice_out = queue();
        let bob_out = queue();
        let alice_sink = alice_out.clone();
        let bob_sink = bob_out.clone();
        let mut alice = Kcp::with_config(0x1234_5678, &KcpConfig::fast(), move |data| {
            alice_sink.borrow_mut().push(data.to_vec());
            Ok(data.len())
        })
        .unwrap();
        let mut bob = Kcp::with_config(0x1234_5678, &KcpConfig::fast(), move |data| {
            bob_sink.borrow_mut().push(data.to_vec());
            Ok(data.len())
        })
        .unwrap();
        assert_eq!(alice.conv(), 0x1234_5678);
        assert_eq!(Kcp::get_conv(&[0x78, 0x56, 0x34, 0x12]), 0x1234_5678);

        alice.update(0);
        bob.update(0);
        let payload = b"hello kcp-io ffi core";
        assert_eq!(alice.send(payload).unwrap(), payload.len());
        alice.flush();
        let packets: Vec<Vec<u8>> = alice_out.borrow_mut().drain(..).collect();
        assert!(!packets.is_empty());
        for pkt in packets {
            bob.input(&pkt).unwrap();
        }
        let mut buf = [0u8; 256];
        let n = bob.recv(&mut buf).unwrap();
        assert_eq!(&buf[..n], payload);

        let reply = b"pong";
        assert_eq!(bob.send(reply).unwrap(), reply.len());
        bob.flush();
        let packets: Vec<Vec<u8>> = bob_out.borrow_mut().drain(..).collect();
        assert!(!packets.is_empty());
        for pkt in packets {
            alice.input(&pkt).unwrap();
        }
        let n = alice.recv(&mut buf).unwrap();
        assert_eq!(&buf[..n], reply);
    }

    #[tokio::test]
    async fn tokio_udp_loopback_roundtrip() {
        let mut listener = KcpListener::bind("127.0.0.1:0", KcpSessionConfig::fast())
            .await
            .unwrap();
        let addr = listener.local_addr();
        let conv = 0x00C0_FFEE;
        let mut client = KcpStream::connect_with_conv(addr, KcpSessionConfig::fast(), conv)
            .await
            .unwrap();
        assert_eq!(client.conv(), conv);

        let (send_result, accept_result) = tokio::join!(
            client.send_kcp(b"hello kcp udp"),
            tokio::time::timeout(Duration::from_secs(3), listener.accept())
        );
        assert_eq!(send_result.unwrap(), 13);
        let (mut server, peer) = accept_result
            .expect("accept timed out")
            .expect("accept failed");
        assert_eq!(peer.ip(), std::net::Ipv4Addr::LOCALHOST);
        assert_eq!(peer.port(), client.local_addr().unwrap().port());
        assert_eq!(server.conv(), conv);

        let data = tokio::time::timeout(Duration::from_secs(3), server.recv_kcp())
            .await
            .expect("server recv timed out")
            .unwrap();
        assert_eq!(&data, b"hello kcp udp");

        server.send_kcp(b"pong").await.unwrap();
        let reply = tokio::time::timeout(Duration::from_secs(3), client.recv_kcp())
            .await
            .expect("client recv timed out")
            .unwrap();
        assert_eq!(&reply, b"pong");
        client.close();
        server.close();
    }
}
