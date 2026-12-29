#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::cast_lossless,
    clippy::doc_markdown,
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    clippy::must_use_candidate,
    clippy::struct_excessive_bools,
    clippy::too_many_lines,
    clippy::wildcard_imports,
    clippy::map_unwrap_or,
    clippy::manual_let_else,
    clippy::needless_pass_by_value,
    clippy::uninlined_format_args,
    clippy::similar_names,
    clippy::module_name_repetitions,
    clippy::module_inception
)]

mod consts;
mod errors;
mod kcp;
mod segment;

pub use errors::{KcpError, Result};
pub use kcp::{Kcp, KcpOutput, LinkState, SendHandle};
pub use segment::Segment;

pub trait Clock {
    fn now_ms(&self) -> u32;
}

#[cfg(feature = "std")]
mod std_clock {
    use super::Clock;
    use std::sync::OnceLock;
    use std::time::Instant;

    static START: OnceLock<Instant> = OnceLock::new();

    pub struct StdClock;

    impl Clock for StdClock {
        fn now_ms(&self) -> u32 {
            let start = START.get_or_init(Instant::now);
            start.elapsed().as_millis() as u32
        }
    }

    static CLOCK: OnceLock<StdClock> = OnceLock::new();

    pub fn current() -> u32 {
        CLOCK.get_or_init(|| StdClock).now_ms()
    }
}

#[cfg(feature = "std")]
pub use std_clock::current;

pub const DEFAULT_MTU: usize = 1400;

pub const HEADER_SIZE: usize = 24;

pub fn session<F>(conv: u32, output: F) -> Kcp<F>
where
    F: Fn(&[u8]),
{
    Kcp::new(conv, output)
}

pub fn feed<F>(kcp: &mut Kcp<F>, packets: &[Vec<u8>]) -> Result<usize>
where
    F: Fn(&[u8]),
{
    let mut total = 0;
    for packet in packets {
        if !packet.is_empty() {
            total += kcp.input(packet)?;
        }
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    type PacketQueue = Rc<RefCell<Vec<Vec<u8>>>>;

    fn queue() -> PacketQueue {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn take_packets(queue: &PacketQueue) -> Vec<Vec<u8>> {
        queue.borrow_mut().drain(..).collect()
    }

    #[test]
    fn constants_and_reexports_are_usable() {
        assert_eq!(DEFAULT_MTU, 1400);
        assert_eq!(HEADER_SIZE, 24);
        let _ = current;
        let kcp = session(0x1234_5678, |_: &[u8]| {});
        assert_eq!(kcp.conv(), 0x1234_5678);
        assert_eq!(kcp.state(), 0);
        assert!(!kcp.is_dead());
        assert_eq!(kcp.wait_snd(), 0);
    }

    #[test]
    fn send_enqueues_segments_and_update_emits_packets() {
        let out: PacketQueue = queue();
        let sink = out.clone();
        let mut kcp = session(0x1122_3344, move |data: &[u8]| {
            sink.borrow_mut().push(data.to_vec());
        });

        let sent = kcp.send(b"hello queen kcp").unwrap();
        assert_eq!(sent, b"hello queen kcp".len());
        assert_eq!(kcp.wait_snd(), 1);

        kcp.update(0);
        assert!(out.borrow().is_empty());
        kcp.update(100);
        let packets = out.borrow();
        assert!(!packets.is_empty());
        for pkt in packets.iter() {
            assert!(pkt.len() >= HEADER_SIZE);
            assert!(pkt.len() <= DEFAULT_MTU);
            assert_eq!(Kcp::<fn(&[u8])>::get_conv(pkt), Some(0x1122_3344));
        }
    }

    #[test]
    fn segment_and_error_types_are_reexported() {
        let seg = Segment::new();
        assert_eq!(seg.conv, 0);
        assert_eq!(seg.cmd, 0);
        let err = KcpError::EmptyData;
        assert!(!format!("{err}").is_empty());
    }

    #[test]
    fn kcp_basic_construction_and_constants() {
        assert_eq!(DEFAULT_MTU, 1400);
        assert_eq!(HEADER_SIZE, 24);

        let kcp = session(0x1234_5678, |_: &[u8]| {});
        assert_eq!(kcp.conv(), 0x1234_5678);
        assert_eq!(kcp.state(), 0);
        assert!(!kcp.is_dead());
        assert_eq!(kcp.wait_snd(), 0);
        assert!(matches!(kcp.peek_size(), Err(KcpError::RecvQueueEmpty)));

        let _ = current;

        let mut kcp = session(42, |_: &[u8]| {});
        let mut buf = [0u8; 64];
        assert!(matches!(kcp.recv(&mut buf), Err(KcpError::RecvQueueEmpty)));
        assert!(matches!(kcp.send(b""), Err(KcpError::EmptyData)));
    }

    #[test]
    fn kcp_segment_encode_decode_and_process_without_network() {
        let mut sent = Segment::new();
        sent.conv = 0x00C0_FFEE;
        sent.cmd = 81;
        sent.frg = 0;
        sent.wnd = 128;
        sent.ts = 10;
        sent.sn = 0;
        sent.una = 0;
        sent.data = b"encoded segment payload".to_vec();

        let mut wire = [0u8; 256];
        let written = sent.encode_to_slice(&mut wire).unwrap();
        assert_eq!(written, HEADER_SIZE + sent.data.len());
        assert_eq!(
            Kcp::<fn(&[u8])>::get_conv(&wire[..written]),
            Some(0x00C0_FFEE)
        );

        let (decoded, consumed) = Segment::decode_from_slice(&wire[..written]).unwrap();
        assert_eq!(consumed, written);
        assert_eq!(decoded.conv, sent.conv);
        assert_eq!(decoded.cmd, sent.cmd);
        assert_eq!(decoded.data, sent.data);

        let mut receiver = session(0x00C0_FFEE, |_: &[u8]| {});
        assert_eq!(receiver.input(&wire[..written]).unwrap(), written);
        let mut out = [0u8; 128];
        let n = receiver.recv(&mut out).unwrap();
        assert_eq!(&out[..n], b"encoded segment payload");
    }

    #[test]
    fn kcp_in_memory_loopback_roundtrip() {
        let alice_out = queue();
        let bob_out = queue();

        let alice_sink = alice_out.clone();
        let bob_sink = bob_out.clone();

        let mut alice = session(0xA11CE, move |data: &[u8]| {
            alice_sink.borrow_mut().push(data.to_vec());
        });
        let mut bob = session(0xA11CE, move |data: &[u8]| {
            bob_sink.borrow_mut().push(data.to_vec());
        });

        alice.set_nodelay(true, 10, 0, true);
        bob.set_nodelay(true, 10, 0, true);

        let payload = b"hello from queen kcp in-memory loopback";
        assert_eq!(alice.send(payload).unwrap(), payload.len());
        assert_eq!(alice.wait_snd(), 1);

        let mut now = 0u32;
        let mut tick = || {
            now += 10;
            now
        };

        let t = tick();
        alice.update(t);
        let packets_to_bob = take_packets(&alice_out);
        assert!(!packets_to_bob.is_empty());
        for packet in &packets_to_bob {
            assert!(packet.len() >= HEADER_SIZE);
            assert!(packet.len() <= DEFAULT_MTU);
            assert_eq!(Kcp::<fn(&[u8])>::get_conv(packet), Some(0xA11CE));
        }
        assert!(feed(&mut bob, &packets_to_bob).unwrap() > 0);

        let mut recv_buf = vec![0u8; 1500];
        let n = bob.recv(&mut recv_buf).unwrap();
        assert_eq!(&recv_buf[..n], payload);

        let t = tick();
        bob.update(t);
        let acks_to_alice = take_packets(&bob_out);
        assert!(!acks_to_alice.is_empty());
        let t = tick();
        alice.update(t);
        feed(&mut alice, &acks_to_alice).unwrap();
        assert_eq!(alice.wait_snd(), 0);

        let reply = b"pong";
        assert_eq!(bob.send(reply).unwrap(), reply.len());
        let t = tick();
        bob.update(t);
        let packets_to_alice = take_packets(&bob_out);
        assert!(!packets_to_alice.is_empty());
        feed(&mut alice, &packets_to_alice).unwrap();
        let n = alice.recv(&mut recv_buf).unwrap();
        assert_eq!(&recv_buf[..n], reply);
        let t = tick();
        alice.update(t);
        let acks_to_bob = take_packets(&alice_out);
        assert!(!acks_to_bob.is_empty());
        let t = tick();
        bob.update(t);
        feed(&mut bob, &acks_to_bob).unwrap();
        assert_eq!(bob.wait_snd(), 0);
    }

    #[test]
    fn kcp_reports_errors_for_malformed_input() {
        let mut kcp = session(7, |_: &[u8]| {});
        assert!(matches!(
            kcp.input(&[0u8; 10]),
            Err(KcpError::InputTooShort { .. })
        ));

        let mut wire = [0u8; HEADER_SIZE];
        wire[0..4].copy_from_slice(&9u32.to_le_bytes());
        wire[4] = 82;
        assert!(matches!(
            kcp.input(&wire),
            Err(KcpError::ConvMismatch {
                expected: 7,
                got: 9
            })
        ));

        let mut wire = [0u8; HEADER_SIZE];
        wire[0..4].copy_from_slice(&7u32.to_le_bytes());
        wire[4] = 200;
        assert!(matches!(
            kcp.input(&wire),
            Err(KcpError::InvalidCmd { cmd: 200 })
        ));
    }
}
