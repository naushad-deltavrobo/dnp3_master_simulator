//! Connection gate: wait for outstation (ClientState::Connected) before running tests.

use dnp3::app::{Listener, MaybeAsync};
use dnp3::tcp::ClientState;
use tokio::sync::watch;
use tracing::info;

/// Listener that forwards ClientState to a watch channel so the main task can wait for Connected.
pub struct StateListener {
    tx: watch::Sender<ClientState>,
}

impl StateListener {
    pub fn new(initial: ClientState) -> (Self, watch::Receiver<ClientState>) {
        let (tx, rx) = watch::channel(initial);
        (Self { tx }, rx)
    }
}

impl Listener<ClientState> for StateListener {
    fn update(&mut self, value: ClientState) -> MaybeAsync<()> {
        let _ = self.tx.send(value);
        info!("connection state: {:?}", value);
        MaybeAsync::ready(())
    }
}

/// Wait until state is Connected or timeout.
pub async fn wait_for_connected(
    mut rx: watch::Receiver<ClientState>,
    wait_timeout: std::time::Duration,
) -> Result<(), ()> {
    loop {
        if *rx.borrow() == ClientState::Connected {
            return Ok(());
        }
        match tokio::time::timeout(wait_timeout, rx.changed()).await {
            Ok(Ok(())) => continue,
            Ok(Err(_)) => return Err(()), // channel closed
            Err(_) => return Err(()),     // timeout
        }
    }
}
