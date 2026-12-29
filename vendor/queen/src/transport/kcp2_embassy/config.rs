#[derive(Debug, Clone)]
pub struct EmbKcpConfig {
    pub nodelay: bool,

    pub interval: u32,

    pub resend: u32,

    pub nc: bool,

    pub sndwnd: u16,

    pub rcvwnd: u16,

    pub mtu: usize,

    pub rx_minrto: u32,

    pub dead_link: u32,

    pub stream: bool,

    pub timeout_ms: u64,
}

impl Default for EmbKcpConfig {
    fn default() -> Self {
        Self {
            nodelay: false,
            interval: 100,
            resend: 0,
            nc: false,
            sndwnd: 32,
            rcvwnd: 128,
            mtu: 1400,
            rx_minrto: 100,
            dead_link: 10,
            stream: false,
            timeout_ms: 30_000,
        }
    }
}

impl EmbKcpConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn high_latency() -> Self {
        Self {
            nodelay: true,
            interval: 150,
            resend: 2,
            nc: false,
            sndwnd: 512,
            rcvwnd: 512,
            mtu: 1400,
            rx_minrto: 300,
            dead_link: 18,
            stream: false,
            timeout_ms: 60_000,
        }
    }

    pub fn high_loss() -> Self {
        Self {
            nodelay: true,
            interval: 80,
            resend: 1,
            nc: true,
            sndwnd: 256,
            rcvwnd: 256,
            mtu: 1400,
            rx_minrto: 80,
            dead_link: 10,
            stream: false,
            timeout_ms: 30_000,
        }
    }

    pub fn low_latency() -> Self {
        Self {
            nodelay: true,
            interval: 10,
            resend: 2,
            nc: true,
            sndwnd: 512,
            rcvwnd: 512,
            mtu: 1400,
            rx_minrto: 30,
            dead_link: 8,
            stream: false,
            timeout_ms: 10_000,
        }
    }

    pub fn embedded_constrained() -> Self {
        Self {
            nodelay: true,
            interval: 50,
            resend: 2,
            nc: true,
            sndwnd: 16,
            rcvwnd: 16,
            mtu: 512,
            rx_minrto: 100,
            dead_link: 10,
            stream: false,
            timeout_ms: 30_000,
        }
    }

    pub fn nodelay(mut self, nodelay: bool, interval: u32, resend: u32, nc: bool) -> Self {
        self.nodelay = nodelay;
        self.interval = interval;
        self.resend = resend;
        self.nc = nc;
        self
    }

    pub fn wndsize(mut self, sndwnd: u16, rcvwnd: u16) -> Self {
        self.sndwnd = sndwnd;
        self.rcvwnd = rcvwnd;
        self
    }

    pub fn mtu(mut self, mtu: usize) -> Self {
        self.mtu = mtu;
        self
    }

    pub fn timeout_ms(mut self, timeout_ms: u64) -> Self {
        self.timeout_ms = timeout_ms;
        self
    }
}
