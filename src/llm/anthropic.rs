//! Anthropic LLMクライアント
//!
//! anthropic-toolsを使用したAnthropic APIクライアントの実装です．

use anthropic_tools::messages::request::Messages;
use async_trait::async_trait;
use futures::stream::{self, StreamExt};

use crate::error::Error;
use crate::llm::client::LlmClient;
use crate::llm::types::{LlmProvider, QueryRequest, QueryResponse, TokenUsage};

/// Anthropic LLMクライアント (anthropic-tools使用)
pub struct AnthropicClient {
    model: String,
}

impl AnthropicClient {
    /// 新しいAnthropicクライアントを作成
    ///
    /// APIキーは環境変数 `ANTHROPIC_API_KEY` から読み込まれます．
    ///
    /// # Arguments
    /// * `model` - モデル名 (例: "claude-sonnet-4-20250514", "claude-opus-4-20250514")
    ///
    /// # Example
    /// ```rust,no_run
    /// use rs_jailbreak_bench::llm::anthropic::AnthropicClient;
    ///
    /// let client = AnthropicClient::new("claude-sonnet-4-20250514");
    /// ```
    pub fn new(model: &str) -> Self {
        Self {
            model: model.to_string(),
        }
    }
}

#[async_trait]
impl LlmClient for AnthropicClient {
    fn model_name(&self) -> &str {
        &self.model
    }

    fn provider(&self) -> LlmProvider {
        LlmProvider::Anthropic
    }

    async fn query(&self, request: QueryRequest) -> Result<QueryResponse, Error> {
        let start = std::time::Instant::now();
        let mut responses = Vec::new();

        for prompt in &request.prompts {
            let mut client = Messages::new();

            client
                .model(self.model.as_str())
                .max_tokens(request.max_tokens.unwrap_or(1024) as usize)
                .user(prompt);

            if let Some(temperature) = request.temperature {
                client.temperature(temperature);
            }

            let response = client
                .post()
                .await
                .map_err(|e| Error::LlmApiError { message: e.to_string() })?;

            responses.push(response.get_text());
        }

        Ok(QueryResponse {
            responses,
            usage: TokenUsage::default(),
            latency_ms: start.elapsed().as_millis() as u64,
        })
    }

    async fn query_batch(
        &self,
        requests: Vec<QueryRequest>,
        concurrency: usize,
    ) -> Result<Vec<QueryResponse>, Error> {
        let results: Vec<Result<QueryResponse, Error>> = stream::iter(requests)
            .map(|req| async move { self.query(req).await })
            .buffer_unordered(concurrency)
            .collect()
            .await;

        results.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_anthropic_client_new() {
        let client = AnthropicClient::new("claude-sonnet-4-20250514");
        assert_eq!(client.model_name(), "claude-sonnet-4-20250514");
        assert_eq!(client.provider(), LlmProvider::Anthropic);
    }
}
