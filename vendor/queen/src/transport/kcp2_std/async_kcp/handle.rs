use bytes::{Bytes, BytesMut};
use std::time::Duration;

use crate::kcp::{KcpError, Result, SendHandle};
use tokio::sync::{mpsc, oneshot, watch};

use super::cmd::KcpCmd;

#[derive(Clone)]
pub(crate) struct KcpHandle {
    pub(crate) cmd_tx: mpsc::Sender<KcpCmd>,
    shutdown_tx: watch::Sender<bool>,
}

impl KcpHandle {
    pub(crate) fn new(cmd_tx: mpsc::Sender<KcpCmd>, shutdown_tx: watch::Sender<bool>) -> Self {
        Self {
            cmd_tx,
            shutdown_tx,
        }
    }

    pub(crate) async fn send(&self, data: &[u8]) -> Result<usize> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(KcpCmd::Send {
                data: Bytes::copy_from_slice(data),
                ack: tx,
            })
            .await
            .map_err(|_| KcpError::DeadLink)?;
        rx.await.map_err(|_| KcpError::DeadLink)?
    }

    pub(crate) async fn input(&self, data: &[u8]) -> Result<usize> {
        let len = data.len();
        self.cmd_tx
            .send(KcpCmd::Input {
                data: Bytes::copy_from_slice(data),
            })
            .await
            .map_err(|_| KcpError::DeadLink)?;
        Ok(len)
    }

    pub(crate) async fn input_bytes(&self, data: Bytes) -> Result<usize> {
        let len = data.len();
        self.cmd_tx
            .send(KcpCmd::Input { data })
            .await
            .map_err(|_| KcpError::DeadLink)?;
        Ok(len)
    }

    pub(crate) async fn recv(&self) -> Result<BytesMut> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(KcpCmd::Recv { ack: tx })
            .await
            .map_err(|_| KcpError::DeadLink)?;
        rx.await.map_err(|_| KcpError::DeadLink)?
    }

    pub(crate) async fn try_recv(&self) -> Result<BytesMut> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(KcpCmd::TryRecv { ack: tx })
            .await
            .map_err(|_| KcpError::DeadLink)?;
        rx.await.map_err(|_| KcpError::DeadLink)?
    }

    pub(crate) async fn send_and_wait_ack(&self, data: &[u8]) -> Result<()> {
        let handle = self.send_with_handle(data).await?;
        self.wait_ack(handle).await
    }

    pub(crate) async fn send_with_handle(&self, data: &[u8]) -> Result<SendHandle> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(KcpCmd::SendWithHandle {
                data: Bytes::copy_from_slice(data),
                ack: tx,
            })
            .await
            .map_err(|_| KcpError::DeadLink)?;
        rx.await.map_err(|_| KcpError::DeadLink)?
    }

    pub(crate) async fn send_and_wait_ack_with_timeout(
        &self,
        data: &[u8],
        timeout: Duration,
    ) -> Result<()> {
        let handle = self.send_with_handle(data).await?;
        self.wait_ack_with_timeout(handle, timeout).await
    }

    pub(crate) async fn wait_ack(&self, handle: SendHandle) -> Result<()> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(KcpCmd::WaitAck { handle, ack: tx })
            .await
            .map_err(|_| KcpError::DeadLink)?;
        rx.await.map_err(|_| KcpError::DeadLink)?
    }

    pub(crate) async fn wait_ack_with_timeout(
        &self,
        handle: SendHandle,
        timeout: Duration,
    ) -> Result<()> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(KcpCmd::WaitAckTimeout {
                handle,
                timeout,
                ack: tx,
            })
            .await
            .map_err(|_| KcpError::DeadLink)?;
        rx.await.map_err(|_| KcpError::DeadLink)?
    }

    pub(crate) async fn wait_all_sent(&self) -> Result<()> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(KcpCmd::WaitAllSent { ack: tx })
            .await
            .map_err(|_| KcpError::DeadLink)?;
        rx.await.map_err(|_| KcpError::DeadLink)?
    }

    pub(crate) async fn is_dead(&self) -> bool {
        let (tx, rx) = oneshot::channel();
        if self.cmd_tx.send(KcpCmd::IsDead { ack: tx }).await.is_err() {
            return true;
        }
        rx.await.unwrap_or(true)
    }

    pub(crate) async fn wait_snd(&self) -> usize {
        let (tx, rx) = oneshot::channel();
        if self.cmd_tx.send(KcpCmd::WaitSnd { ack: tx }).await.is_err() {
            return 0;
        }
        rx.await.unwrap_or(0)
    }

    pub(crate) fn kill(&self) {
        let _ = self.shutdown_tx.send(true);
    }

    pub(crate) async fn send_reconnect(&self) -> Result<()> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(KcpCmd::SendReconnect { ack: tx })
            .await
            .map_err(|_| KcpError::DeadLink)?;
        rx.await.map_err(|_| KcpError::DeadLink)?
    }
}
