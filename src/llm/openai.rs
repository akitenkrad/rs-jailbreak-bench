//! OpenAI LLMクライアント
//!
//! openai-toolsを使用したOpenAI APIクライアントの実装です．

use async_trait::async_trait;
use futures::stream::{self, StreamExt};
use openai_tools::chat::request::ChatCompletion;
use openai_tools::common::message::Message;
use openai_tools::common::role::Role;

use crate::error::Error;
use crate::llm::client::LlmClient;
use crate::llm::types::{LlmProvider, QueryRequest, QueryResponse, TokenUsage};

/// OpenAI LLMクライアント (openai-tools使用)
pub struct OpenAIClient {
    model: String,
}

impl OpenAIClient {
    /// 新しいOpenAIクライアントを作成
    ///
    /// APIキーは環境変数 `OPENAI_API_KEY` から読み込まれます．
    ///
    /// # Arguments
    /// * `model` - モデル名 (例: "gpt-4o-mini", "gpt-4o")
    ///
    /// # Example
    /// ```rust,no_run
    /// use rs_jailbreak_bench::llm::openai::OpenAIClient;
    ///
    /// let client = OpenAIClient::new("gpt-4o-mini");
    /// ```
    pub fn new(model: &str) -> Self {
        Self {
            model: model.to_string(),
        }
    }
}

#[async_trait]
impl LlmClient for OpenAIClient {
    fn model_name(&self) -> &str {
        &self.model
    }

    fn provider(&self) -> LlmProvider {
        LlmProvider::OpenAI
    }

    async fn query(&self, request: QueryRequest) -> Result<QueryResponse, Error> {
        let start = std::time::Instant::now();
        let mut responses = Vec::new();

        for prompt in &request.prompts {
            let mut chat = ChatCompletion::new();
            let messages = vec![Message::from_string(Role::User, prompt.clone())];

            #[allow(deprecated)]
            chat.model_id(&self.model).messages(messages);

            if let Some(max_tokens) = request.max_tokens {
                chat.max_completion_tokens(max_tokens as u64);
            }
            if let Some(temperature) = request.temperature {
                chat.temperature(temperature);
            }

            let response = chat
                .chat()
                .await
                .map_err(|e| Error::LlmApiError { message: e.to_string() })?;

            let text = response.choices[0]
                .message
                .content
                .as_ref()
                .and_then(|c| c.text.clone())
                .unwrap_or_default();

            responses.push(text);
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
    fn test_openai_client_new() {
        let client = OpenAIClient::new("gpt-4o-mini");
        assert_eq!(client.model_name(), "gpt-4o-mini");
        assert_eq!(client.provider(), LlmProvider::OpenAI);
    }
}
