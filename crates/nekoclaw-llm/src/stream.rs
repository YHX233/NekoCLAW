use futures::Stream;
use pin_project_lite::pin_project;
use std::pin::Pin;
use std::task::{Context, Poll};

use crate::types::StreamChunk;

pin_project! {
    pub struct StreamResponse {
        #[pin]
        inner: Pin<Box<dyn Stream<Item = Result<StreamChunk, crate::error::LlmError>> + Send>>,
    }
}

impl StreamResponse {
    pub fn new<S>(stream: S) -> Self
    where
        S: Stream<Item = Result<StreamChunk, crate::error::LlmError>> + Send + 'static,
    {
        Self {
            inner: Box::pin(stream),
        }
    }
}

impl Stream for StreamResponse {
    type Item = Result<StreamChunk, crate::error::LlmError>;
    
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.project().inner.poll_next(cx)
    }
}
