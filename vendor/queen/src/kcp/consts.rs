pub(crate) const CMD_RECONNECT: u8 = 0x80;
pub(crate) const CMD_PUSH: u8 = 81;
pub(crate) const CMD_ACK: u8 = 82;
pub(crate) const CMD_WASK: u8 = 83;
pub(crate) const CMD_WINS: u8 = 84;

pub(crate) const ASK_SEND: u32 = 1;
pub(crate) const ASK_TELL: u32 = 2;

pub(crate) const RTO_NDL: u32 = 30;
pub(crate) const RTO_DEF: u32 = 200;
pub(crate) const RTO_MIN: u32 = 100;
pub(crate) const RTO_MAX: u32 = 60000;
pub(crate) const WND_SND: u16 = 32;
pub(crate) const WND_RCV: u16 = 128;
pub(crate) const MTU_DEF: usize = 1400;
pub(crate) const INTERVAL: u32 = 100;
pub(crate) const OVERHEAD: usize = 24;
pub(crate) const DEADLINK: u32 = 20;
pub(crate) const THRESH_INIT: u16 = 2;
pub(crate) const THRESH_MIN: u16 = 2;
pub(crate) const PROBE_INIT: u32 = 7000;
pub(crate) const PROBE_LIMIT: u32 = 120_000;
pub(crate) const FASTACK_LIMIT: u32 = 5;
