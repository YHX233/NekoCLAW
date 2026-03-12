pub mod client;
pub mod error;
pub mod message;
pub mod provider;
pub mod stream;
pub mod types;

pub use client::LlmClient;
pub use error::{LlmError, LlmResult};
pub use message::{Message, MessageContent, MessageRole};
pub use provider::{LlmProvider, ProviderConfig};

pub fn create_client_for_provider(provider: LlmProvider) -> crate::LlmResult<crate::LlmClient> {
    let config = ProviderConfig::for_provider(provider);
    crate::LlmClient::new(config)
}

pub fn get_available_providers() -> Vec<(LlmProvider, bool)> {
    LlmProvider::all_providers()
        .into_iter()
        .map(|p| {
            let is_configured = p.default_api_key_env()
                .map(|env| std::env::var(&env).is_ok())
                .unwrap_or(true);
            (p, is_configured)
        })
        .collect()
}
pub use stream::StreamResponse;
pub use types::*;
