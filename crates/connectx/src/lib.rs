pub mod algo;
pub mod data;
pub mod error;
pub mod http;
pub mod net;
pub mod vendor;

pub use data::{cache, coalesce, compress};
pub use net::{dialer as connect, pool, resolver, tls, transport};

pub use algo::{
    AdaptiveLimiter, AdaptiveWindow, AdaptiveWindowConfig, Permit, VendorCc, VendorCcKind,
    WindowState, WindowStats,
};
pub use data::{Coalesced, Coalescer, Compression, TtlCache};
pub use error::{Error, Result};
pub use http::{Client, ClientConfig, HttpUrl, Method, Request, Response};
pub use net::dialer::{HappyEyeballsConfig, connect, happy_eyeballs_connect, interleave_addresses};
pub use net::pool::{ConnectionPool, PoolConfig, PoolKey, PoolStats, PooledConnection, Scheme};
pub use net::resolver::{CachedResolver, Resolver, SystemResolver};
pub use net::tls::TlsConfig;
pub use vendor::{KcpConfig, KcpNoDelay, KcpSession, VendorSelfCheck, linked_versions, self_check};
