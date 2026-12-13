//! The `grammers` transport (`docs/SYNC_SPEC.md` §1, §7).
//!
//! Everything here is a thin, typed wrapper over a connected
//! [`grammers_client::Client`]: reading the channel, uploading one part as a
//! document with a `TGCLD1` caption, editing that caption, and deleting a
//! message. The policy decisions (how long to wait, which login step follows
//! which) stay in the pure part of this crate; this module only performs the
//! remote call and reports what happened.

// grammers 0.8 deprecates the file session in favour of storages backed by a
// native sqlite, which this workspace deliberately keeps out of the build (see
// `vendor/sqlite`). The file session is the only persistent option left, and it
// is what the app wants: one session file, no second database.
#![allow(deprecated)]

use grammers_client::types::Peer;
use grammers_client::{Client, InputMessage};
use grammers_mtsender::{InvocationError, SenderPool};
use grammers_session::storages::TlSession;
use std::path::Path;
use std::sync::Arc;

/// One channel message as the sync layer sees it, before its caption is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelMessage {
    /// Telegram message id, the join key with the index.
    pub id: i32,
    /// The message caption; Telegram stores it in the message text.
    pub caption: String,
}

/// A failure of one remote operation.
#[derive(Debug, thiserror::Error)]
pub enum TransportError {
    /// The Telegram RPC failed; the message is the RPC error.
    #[error("telegram rpc failed: {0}")]
    Rpc(String),
    /// Reading the session or a local file failed.
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

impl From<InvocationError> for TransportError {
    fn from(error: InvocationError) -> Self {
        Self::Rpc(error.to_string())
    }
}

/// A connected account.
///
/// The session is kept so it can be persisted after a successful operation, and
/// the client is cheap to clone because it shares one connection pool.
#[derive(Clone)]
pub struct Telegram {
    client: Client,
    session: Arc<TlSession>,
}

impl std::fmt::Debug for Telegram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Telegram").finish_non_exhaustive()
    }
}

impl Telegram {
    /// Connects (or reconnects) with a stored session, spawning the sender on
    /// the current Tokio runtime.
    ///
    /// # Errors
    ///
    /// Returns [`TransportError::Io`] when the session file cannot be read or
    /// created.
    pub async fn connect(api_id: i32, session_path: &Path) -> Result<Self, TransportError> {
        let session = Arc::new(TlSession::load_file_or_create(session_path)?);
        let pool = SenderPool::new(Arc::clone(&session), api_id);
        let client = Client::new(&pool);
        let SenderPool { runner, .. } = pool;
        tokio::spawn(runner.run());
        Ok(Self { client, session })
    }

    /// Whether the stored session is still authorized.
    ///
    /// # Errors
    ///
    /// Returns [`TransportError::Rpc`] when Telegram cannot be reached.
    pub async fn is_authorized(&self) -> Result<bool, TransportError> {
        Ok(self.client.is_authorized().await?)
    }

    /// Persists the session so the next start skips the login.
    ///
    /// # Errors
    ///
    /// Returns [`TransportError::Io`] when the file cannot be written.
    pub fn save_session(&self, session_path: &Path) -> Result<(), TransportError> {
        Ok(self.session.save_to_file(session_path)?)
    }

    /// Resolves a public channel username to a peer.
    ///
    /// # Errors
    ///
    /// Returns [`TransportError::Rpc`] when Telegram cannot be reached.
    pub async fn resolve_channel(&self, username: &str) -> Result<Option<Peer>, TransportError> {
        Ok(self.client.resolve_username(username).await?)
    }

    /// Reads up to `limit` messages, oldest first, as raw id + caption pairs.
    ///
    /// # Errors
    ///
    /// Returns [`TransportError::Rpc`] when the listing fails.
    pub async fn scan(
        &self,
        peer: &Peer,
        limit: usize,
    ) -> Result<Vec<ChannelMessage>, TransportError> {
        let mut iter = self.client.iter_messages(peer);
        let mut out = Vec::new();
        while let Some(message) = iter.next().await? {
            out.push(ChannelMessage {
                id: message.id(),
                caption: message.text().to_owned(),
            });
            if out.len() >= limit {
                break;
            }
        }
        Ok(out)
    }

    /// Uploads one local part as a document with `caption`, returning its
    /// message id.
    ///
    /// # Errors
    ///
    /// Returns [`TransportError::Io`] when the file cannot be read and
    /// [`TransportError::Rpc`] when the send fails.
    pub async fn upload(
        &self,
        peer: &Peer,
        path: &Path,
        caption: &str,
    ) -> Result<i32, TransportError> {
        let uploaded = self.client.upload_file(path).await?;
        let message = InputMessage::new()
            .text(caption.to_owned())
            .document(uploaded);
        let sent = self.client.send_message(peer, message).await?;
        Ok(sent.id())
    }

    /// Replaces the caption of an existing message.
    ///
    /// # Errors
    ///
    /// Returns [`TransportError::Rpc`] when the edit fails.
    pub async fn edit_caption(
        &self,
        peer: &Peer,
        message_id: i32,
        caption: &str,
    ) -> Result<(), TransportError> {
        self.client
            .edit_message(
                peer,
                message_id,
                InputMessage::new().text(caption.to_owned()),
            )
            .await?;
        Ok(())
    }

    /// Deletes one message from the channel.
    ///
    /// # Errors
    ///
    /// Returns [`TransportError::Rpc`] when the delete fails.
    pub async fn delete(&self, peer: &Peer, message_id: i32) -> Result<(), TransportError> {
        self.client.delete_messages(peer, &[message_id]).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_rpc_failure_is_reported_with_its_message() {
        let error = TransportError::Rpc("FLOOD_WAIT_30".to_owned());
        assert_eq!(error.to_string(), "telegram rpc failed: FLOOD_WAIT_30");
    }

    #[test]
    fn an_io_failure_is_labeled() {
        let error = TransportError::from(std::io::Error::new(std::io::ErrorKind::NotFound, "x"));
        assert_eq!(error.to_string(), "io: x");
    }

    #[test]
    fn a_channel_message_keeps_the_join_key_and_the_caption() {
        let message = ChannelMessage {
            id: 42,
            caption: "TGCLD1|clip.mp4|0|10|ab".to_owned(),
        };
        assert_eq!(message.id, 42);
        assert!(message.caption.starts_with("TGCLD1|"));
    }
}
