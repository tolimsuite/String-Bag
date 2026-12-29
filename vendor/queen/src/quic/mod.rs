#[path = "tquic/ranges.rs"]
pub mod tquic_ranges;
#[path = "tquic/timer_queue.rs"]
pub mod tquic_timer_queue;
#[path = "tquic/window.rs"]
pub mod tquic_window;

pub mod tquic {
    pub use super::tquic_ranges as ranges;
    pub use super::tquic_timer_queue as timer_queue;
    pub use super::tquic_window as window;
}

#[path = "quiche/buffers.rs"]
pub mod quiche_buffers;
#[path = "quiche/flowcontrol.rs"]
pub mod quiche_flowcontrol;
#[path = "quiche/minmax.rs"]
pub mod quiche_minmax;
#[path = "quiche/rand.rs"]
pub mod quiche_rand;
#[path = "quiche/ranges.rs"]
pub mod quiche_ranges;

pub mod quiche {
    pub use super::quiche_buffers as buffers;
    pub use super::quiche_flowcontrol as flowcontrol;
    pub use super::quiche_minmax as minmax;
    pub use super::quiche_rand as rand;
    pub use super::quiche_ranges as ranges;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuicVendor {
    pub name: &'static str,

    pub language: &'static str,

    pub source_path: &'static str,

    pub tls_backend: &'static str,

    pub compiled: bool,

    pub notes: &'static str,
}

const VENDORS: &[QuicVendor] = &[
    QuicVendor {
        name: "tquic",
        language: "Rust",
        source_path: "src/quic/tquic",
        tls_backend: "BoringSSL (deps/boringssl submodule, cmake)",
        compiled: false,
        notes: "v1.6.0；完整栈依赖空的 BoringSSL 子模块与 cmake，不编译；纯 Rust 子模块 ranges/window/timer_queue 已编译。",
    },
    QuicVendor {
        name: "quiche",
        language: "Rust",
        source_path: "src/quic/quiche",
        tls_backend: "BoringSSL via boring/boring-sys crate",
        compiled: false,
        notes: "v0.30.2；完整栈依赖 workspace 继承与 BoringSSL/boring，不编译；纯 Rust 子模块 ranges/minmax/buffers/flowcontrol/rand 已编译。",
    },
    QuicVendor {
        name: "msquic",
        language: "C/C++ (Rust bindings in src/rs)",
        source_path: "not vendored (reference: msquic-main/src/rs)",
        tls_backend: "Schannel / OpenSSL / BoringSSL (build-selectable)",
        compiled: false,
        notes: "仅登记为外部参考，未随仓保留源码，不参与构建。",
    },
];

pub fn vendors() -> &'static [QuicVendor] {
    VENDORS
}

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub const UPSTREAM_VERSIONS: &str = "tquic 1.6.0; quiche 0.30.2; msquic (main, reference only)";

pub fn find(name: &str) -> Option<&'static QuicVendor> {
    VENDORS
        .iter()
        .find(|vendor| vendor.name.eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendors_contains_tquic_quiche_msquic() {
        let names: Vec<&str> = vendors().iter().map(|v| v.name).collect();
        assert_eq!(names, ["tquic", "quiche", "msquic"]);
        assert!(find("TQUIC").is_some());
        assert!(find("quiche").is_some());
        assert!(find("MsQuic").is_some());
        assert!(find("unknown").is_none());
    }

    #[test]
    fn vendor_metadata_is_complete() {
        for vendor in vendors() {
            assert!(!vendor.name.is_empty());
            assert!(!vendor.language.is_empty());
            assert!(!vendor.source_path.is_empty());
            assert!(!vendor.tls_backend.is_empty());
            assert!(!vendor.notes.is_empty());
            assert!(!vendor.compiled);
        }

        let manifest_dir = env!("CARGO_MANIFEST_DIR");
        for (name, lib, header) in [
            (
                "tquic",
                "src/quic/tquic/lib.rs",
                "src/quic/tquic/include/tquic.h",
            ),
            (
                "quiche",
                "src/quic/quiche/lib.rs",
                "src/quic/quiche/include/quiche.h",
            ),
        ] {
            let vendor = find(name).expect("vendor registered");
            let root = std::path::Path::new(manifest_dir).join(vendor.source_path);
            assert!(root.join("lib.rs").is_file(), "missing {lib}");
            assert!(std::path::Path::new(manifest_dir).join(header).is_file());
        }
    }

    #[test]
    fn version_matches_crate_version() {
        assert_eq!(version(), crate::VERSION);
        assert_eq!(version(), env!("CARGO_PKG_VERSION"));
        assert!(!UPSTREAM_VERSIONS.is_empty());
    }
}

#[cfg(test)]
mod compiled_api_tests {
    use super::quiche::{
        buffers::{BufFactory, BufSplit, DefaultBufFactory},
        flowcontrol::FlowControl,
        minmax::Minmax,
        rand,
        ranges::RangeSet as QuicheRangeSet,
    };
    use super::tquic::{
        ranges::RangeSet as TquicRangeSet, timer_queue::TimerQueue, window::SeqNumWindow,
    };
    use std::time::{Duration, Instant};

    #[test]
    fn tquic_ranges_window_and_timer_are_callable() {
        let mut ranges = TquicRangeSet::new(8);
        ranges.insert(1..10);
        ranges.insert(5..20);
        assert_eq!(ranges.min(), Some(1));
        assert_eq!(ranges.max(), Some(19));
        assert!(ranges.contains(15));
        assert_eq!(ranges.peek_min(), Some(1..20));
        assert_eq!(ranges.pop_min(), Some(1..20));
        assert!(ranges.is_empty());

        let mut window = SeqNumWindow::default();
        window.insert(10);
        assert!(window.contains(10));
        assert!(!window.contains(9));

        let mut timers = TimerQueue::with_capacity(4);
        let now = Instant::now();
        timers.add(1, Duration::from_millis(50), now);
        timers.add(2, Duration::from_millis(20), now);
        assert_eq!(timers.time_remaining(now), Some(Duration::from_millis(20)));
        assert_eq!(timers.next_expire(now + Duration::from_millis(25)), Some(2));
        timers.del(&1);
        assert!(timers.is_empty());
        assert_eq!(timers.time_remaining(now), None);
    }

    #[test]
    fn quiche_ranges_flowcontrol_minmax_buffers_and_rand_are_callable() {
        let mut ranges = QuicheRangeSet::new(4);
        ranges.insert(10..20);
        ranges.insert(30..40);
        assert!(ranges.contains(15));
        assert_eq!(ranges.first(), Some(10));
        assert_eq!(ranges.last(), Some(39));
        assert_eq!(ranges.iter().collect::<Vec<_>>(), vec![10..20, 30..40]);
        assert_eq!(ranges.flatten().collect::<Vec<_>>().len(), 20);
        ranges.remove_until(15);
        assert!(!ranges.contains(14));
        assert!(ranges.contains(16));

        let now = Instant::now();
        let mut flow = FlowControl::new(100, 20, 100);
        flow.add_consumed(85);
        assert!(!flow.should_update_max_data());
        flow.add_consumed(10);
        assert!(flow.should_update_max_data());
        assert_eq!(flow.max_data_next(), 115);
        flow.update_max_data(now);
        assert_eq!(flow.max_data(), 115);
        flow.autotune_window(now + Duration::from_millis(5), Duration::from_millis(10));
        assert_eq!(flow.window(), 40);
        flow.ensure_window_lower_bound(150);
        assert_eq!(flow.window(), 100);

        let mut minmax = Minmax::new(Duration::from_millis(100));
        assert_eq!(
            minmax.running_min(Duration::from_secs(1), now, Duration::from_millis(80)),
            Duration::from_millis(80)
        );

        let buf = DefaultBufFactory::buf_from_slice(b"hello");
        assert_eq!(buf.as_ref(), b"hello");
        assert_eq!(DefaultBufFactory::dgram_buf_from_slice(b"world"), b"world");
        let mut bytes = bytes::Bytes::from_static(b"abcdef");
        let tail = bytes.split_at(2);
        assert_eq!(&bytes[..], b"ab");
        assert_eq!(&tail[..], b"cdef");

        let mut random = [0u8; 16];
        rand::rand_bytes(&mut random);
        let _ = rand::rand_u8();
        let _ = rand::rand_u64();
        assert!(rand::rand_u64_uniform(10) < 10);
        assert_eq!(rand::rand_u64_uniform(0), 0);
    }

    #[test]
    fn vendor_notes_mention_compiled_modules() {
        assert!(super::find("tquic").unwrap().notes.contains("已编译"));
        assert!(super::find("quiche").unwrap().notes.contains("已编译"));
    }
}
