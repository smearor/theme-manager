//! `SubscriptionStream` - the decoded item stream owning the
//! connection actor task: the actor drives socket I/O on the
//! runtime (keepalives get answered between consumer polls), and
//! dropping the stream aborts the actor and closes the socket.

use crate::ClientError;
use futures::StreamExt;
use futures::stream::BoxStream;
use futures_lite::Stream;
use std::pin::Pin;
use std::task::Context;
use std::task::Poll;
use tokio::task::JoinHandle;

/// Decoded subscription stream that owns the connection actor;
/// dropping it aborts the actor task and closes the socket.
pub(crate) struct SubscriptionStream<T> {
    /// Decoded subscription items.
    inner: BoxStream<'static, Result<T, ClientError>>,
    /// The connection actor driving socket I/O on the runtime.
    actor: JoinHandle<()>,
}

impl<T> SubscriptionStream<T> {
    /// Wraps the decoded `inner` stream and its `actor` task.
    pub(crate) fn new(inner: BoxStream<'static, Result<T, ClientError>>, actor: JoinHandle<()>) -> Self {
        Self { inner, actor }
    }
}

impl<T> Stream for SubscriptionStream<T> {
    type Item = Result<T, ClientError>;

    /// Delegates to the wrapped subscription stream.
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.inner.poll_next_unpin(cx)
    }
}

impl<T> Drop for SubscriptionStream<T> {
    /// Aborts the actor task - its `Drop` closes the socket.
    fn drop(&mut self) {
        self.actor.abort();
    }
}
