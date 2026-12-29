pub mod nest;
pub mod queen;
pub mod trochilus;

pub use nest::{
    kcp_impl_version as nest_kcp_impl_version, msquic_impl_version as nest_msquic_impl_version,
    msquic_self_test as nest_msquic_self_test, msquic_toeplitz_hash as nest_msquic_toeplitz_hash,
    netfast_hash as nest_netfast_hash, netfast_impl_version as nest_netfast_impl_version,
    netfast_self_test as nest_netfast_self_test, version as nest_version,
};
pub use trochilus::{
    brynet_version as trochilus_brynet_version, loopback_echo as trochilus_loopback_echo,
    version as trochilus_version, xtcp_self_test as trochilus_xtcp_self_test,
    xtcp_version as trochilus_xtcp_version,
};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct VendorVersions {
    pub nest: String,
    pub nest_kcp_impl: String,
    pub nest_msquic_impl: String,
    pub nest_netfast_impl: String,
    pub trochilus: String,
    pub brynet: String,
    pub xtcp: String,
    pub queen: String,
}

pub fn versions() -> VendorVersions {
    VendorVersions {
        nest: nest::version().to_string(),
        nest_kcp_impl: nest::kcp_impl_version().to_string(),
        nest_msquic_impl: nest::msquic_impl_version().to_string(),
        nest_netfast_impl: nest::netfast_impl_version().to_string(),
        trochilus: trochilus::version().to_string(),
        brynet: trochilus::brynet_version().to_string(),
        xtcp: trochilus::xtcp_version().to_string(),
        queen: queen::version().to_string(),
    }
}
