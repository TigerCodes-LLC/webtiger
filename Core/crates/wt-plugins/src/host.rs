//! The plugins' thread (114 D2): a [`Runner`] of its own, made on it and
//! never leaving it, as QuickJS's runtimes may not.
//!
//! It waits for what the core says, with no timer while no runtime is alive:
//! an idle core wakes for nothing (000 §7). While one is, it wakes when the
//! next thing is to end ([`Runner::next_deadline`]). It ends when the [`Host`]
//! that started it is dropped.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Instant;

use crate::{FromHost, Limits, Runner, ToHost};

/// The core's end of the plugins' thread.
pub struct Host {
    sender: Sender<ToHost>,
}

impl Host {
    /// Starts the plugins' thread. What the plugins say is handed to `told`,
    /// on that thread, in order.
    ///
    /// # Errors
    /// When the system gives no thread.
    pub fn start(
        limits: Limits,
        told: impl Fn(FromHost) + Send + 'static,
    ) -> std::io::Result<Host> {
        let (sender, receiver) = mpsc::channel();
        thread::Builder::new()
            .name("webtiger-plugins".to_owned())
            .spawn(move || serve(&receiver, limits, &told))?;
        Ok(Host { sender })
    }

    /// Hands the thread something the core says. Nothing is said back when
    /// the thread is gone.
    pub fn send(&self, message: ToHost) {
        // The thread ends only when this host is dropped.
        let _ = self.sender.send(message);
    }
}

fn serve(receiver: &Receiver<ToHost>, limits: Limits, told: &impl Fn(FromHost)) {
    let mut runner = Runner::new(limits);
    loop {
        let message = match runner.next_deadline() {
            None => match receiver.recv() {
                Ok(message) => Some(message),
                Err(_) => return,
            },
            Some(deadline) => {
                match receiver.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                    Ok(message) => Some(message),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        };
        let mut said = match message {
            Some(message) => runner.handle(message, Instant::now()),
            None => Vec::new(),
        };
        // After every message too: a core that says something more often
        // than anything ends would otherwise keep it from ending.
        said.extend(runner.tick(Instant::now()));
        for one in said {
            told(one);
        }
    }
}
