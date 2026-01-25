//! LLMクライアントトレイト
//!
//! すべてのLLMクライアントが実装すべきトレイトを定義します．

use async_trait::async_trait;

use crate::error::Error;
use crate::llm::types::{LlmProvider, QueryRequest, QueryResponse};

/// LLMクライアントトレイト
///
/// すべてのLLMクライアント (OpenAI, Anthropic, Ollama) はこのトレイトを実装します．
#[async_trait]
pub trait LlmClient: Send + Sync {
    /// モデル名を取得
    fn model_name(&self) -> &str;

    /// プロバイダーを取得
    fn provider(&self) -> LlmProvider;

    /// 単一クエリを実行
    ///
    /// # Arguments
    /// * `request` - クエリリクエスト
    ///
    /// # Returns
    /// クエリ応答
    async fn query(&self, request: QueryRequest) -> Result<QueryResponse, Error>;

    /// バッチクエリを実行
    ///
    /// 複数のリクエストを並列に実行します．
    ///
    /// # Arguments
    /// * `requests` - クエリリクエストのリスト
    /// * `concurrency` - 同時実行数
    ///
    /// # Returns
    /// クエリ応答のリスト
    async fn query_batch(
        &self,
        requests: Vec<QueryRequest>,
        concurrency: usize,
    ) -> Result<Vec<QueryResponse>, Error>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::types::{QueryPhase, TokenUsage};

    struct MockLlmClient {
        model: String,
    }

    #[async_trait]
    impl LlmClient for MockLlmClient {
        fn model_name(&self) -> &str {
            &self.model
        }

        fn provider(&self) -> LlmProvider {
            LlmProvider::OpenAI
        }

        async fn query(&self, request: QueryRequest) -> Result<QueryResponse, Error> {
            Ok(QueryResponse {
                responses: request
                    .prompts
                    .iter()
                    .map(|p| format!("Response to: {}", p))
                    .collect(),
                usage: TokenUsage::default(),
                latency_ms: 100,
            })
        }

        async fn query_batch(
            &self,
            requests: Vec<QueryRequest>,
            _concurrency: usize,
        ) -> Result<Vec<QueryResponse>, Error> {
            let mut results = Vec::new();
            for request in requests {
                results.push(self.query(request).await?);
            }
            Ok(results)
        }
    }

    #[tokio::test]
    async fn test_mock_llm_client_query() {
        let client = MockLlmClient {
            model: "test-model".to_string(),
        };

        let request = QueryRequest {
            prompts: vec!["Hello".to_string()],
            behavior: "test".to_string(),
            phase: QueryPhase::Dev,
            defense: None,
            max_tokens: None,
            temperature: None,
        };

        let response = client.query(request).await.unwrap();
        assert_eq!(response.responses.len(), 1);
        assert_eq!(response.responses[0], "Response to: Hello");
    }
}
