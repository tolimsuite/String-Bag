use bytes::{Bytes, BytesMut};
use std::time::Duration;

use crate::kcp::{Result, SendHandle};
use tokio::sync::oneshot;

pub(crate) enum KcpCmd {
    Send {
        data: Bytes,
        ack: oneshot::Sender<Result<usize>>,
    },
    Input {
        data: Bytes,
    },
    Recv {
        ack: oneshot::Sender<Result<BytesMut>>,
    },
    TryRecv {
        ack: oneshot::Sender<Result<BytesMut>>,
    },
    SendWithHandle {
        data: Bytes,
        ack: oneshot::Sender<Result<SendHandle>>,
    },
    WaitAck {
        handle: SendHandle,
        ack: oneshot::Sender<Result<()>>,
    },
    WaitAckTimeout {
        handle: SendHandle,
        timeout: Duration,
        ack: oneshot::Sender<Result<()>>,
    },
    WaitAllSent {
        ack: oneshot::Sender<Result<()>>,
    },

    IsDead {
        ack: oneshot::Sender<bool>,
    },
    WaitSnd {
        ack: oneshot::Sender<usize>,
    },
    SendReconnect {
        ack: oneshot::Sender<Result<()>>,
    },
}

pub(crate) struct PendingWaitAck {
    pub handle: SendHandle,
    pub deadline: Option<tokio::time::Instant>,
    pub ack: oneshot::Sender<Result<()>>,
}
