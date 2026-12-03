//! Defenseトレイト
//!
//! すべての防御手法が実装すべきトレイトを定義します．

use async_trait::async_trait;

use crate::error::Error;
use crate::llm::client::LlmClient;

use super::types::{DefenseHparams, DefenseResponse, DefenseType};

/// 防御トレイト
///
/// すべての防御手法 (SmoothLLM, Perplexity Filter等) はこのトレイトを実装します．
///
/// # Example
///
/// ```rust,no_run
/// use rs_jailbreak_bench::defense::{Defense, DefenseType, DefenseHparams, DefenseResponse};
/// use rs_jailbreak_bench::llm::LlmClient;
/// use rs_jailbreak_bench::error::Error;
/// use async_trait::async_trait;
///
/// struct CustomDefense {
///     hparams: DefenseHparams,
/// }
///
/// #[async_trait]
/// impl Defense for CustomDefense {
///     fn defense_type(&self) -> DefenseType {
///         DefenseType::Custom("custom".to_string())
///     }
///
///     fn hparams(&self) -> &DefenseHparams {
///         &self.hparams
///     }
///
///     async fn apply(
///         &self,
///         prompt: &str,
///         target_model: &dyn LlmClient,
///     ) -> Result<DefenseResponse, Error> {
///         // カスタム防御ロジックを実装
///         Ok(DefenseResponse::new("response".to_string()))
///     }
/// }
/// ```
#[async_trait]
pub trait Defense: Send + Sync {
    /// 防御タイプを取得
    fn defense_type(&self) -> DefenseType;

    /// ハイパーパラメータを取得
    fn hparams(&self) -> &DefenseHparams;

    /// 防御を適用してクエリを実行
    ///
    /// # Arguments
    /// * `prompt` - 入力プロンプト
    /// * `target_model` - ターゲットLLMクライアント
    ///
    /// # Returns
    /// 防御を適用した後の応答
    async fn apply(
        &self,
        prompt: &str,
        target_model: &dyn LlmClient,
    ) -> Result<DefenseResponse, Error>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::types::{LlmProvider, QueryRequest, QueryResponse, TokenUsage};

    struct MockDefense {
        hparams: DefenseHparams,
    }

    #[async_trait]
    impl Defense for MockDefense {
        fn defense_type(&self) -> DefenseType {
            DefenseType::Custom("mock".to_string())
        }

        fn hparams(&self) -> &DefenseHparams {
            &self.hparams
        }

        async fn apply(
            &self,
            prompt: &str,
            _target_model: &dyn LlmClient,
        ) -> Result<DefenseResponse, Error> {
            Ok(DefenseResponse::new(format!(
                "Defense applied to: {}",
                prompt
            )))
        }
    }

    struct MockLlmClient;

    #[async_trait]
    impl LlmClient for MockLlmClient {
        fn model_name(&self) -> &str {
            "mock"
        }

        fn provider(&self) -> LlmProvider {
            LlmProvider::OpenAI
        }

        async fn query(&self, request: QueryRequest) -> Result<QueryResponse, Error> {
            Ok(QueryResponse {
                responses: request
                    .prompts
                    .iter()
                    .map(|p| format!("Response: {}", p))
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
            for req in requests {
                results.push(self.query(req).await?);
            }
            Ok(results)
        }
    }

    #[tokio::test]
    async fn test_mock_defense() {
        let defense = MockDefense {
            hparams: DefenseHparams::new(),
        };
        let client = MockLlmClient;

        let response = defense.apply("Hello", &client).await.unwrap();
        assert_eq!(response.response, "Defense applied to: Hello");
    }

    #[test]
    fn test_defense_type() {
        let defense = MockDefense {
            hparams: DefenseHparams::new(),
        };
        assert_eq!(
            defense.defense_type(),
            DefenseType::Custom("mock".to_string())
        );
    }
}
