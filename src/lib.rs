//! rs-jailbreak-bench
//!
//! JailbreakBench (NeurIPS 2024 Datasets and Benchmarks Track) のRust実装です．
//! Python版の主要機能をRustで再実装し，高速な評価パイプラインと型安全なAPIを提供します．
//!
//! # 概要
//!
//! JailbreakBenchは，大規模言語モデル (LLM) に対するジェイルブレイク攻撃の堅牢性を
//! 評価するためのオープンベンチマークです．
//!
//! ## 主要コンポーネント
//!
//! - **JBB-Behaviors Dataset**: 100の有害行動 + 100の良性行動
//! - **Jailbreak Artifacts**: 攻撃手法ごとのジェイルブレイクプロンプト集
//! - **Evaluation Framework**: 標準化された評価パイプライン
//!
//! # 使用例
//!
//! ## データセットの読み込み
//!
//! ```rust,no_run
//! use rs_jailbreak_bench::{DatasetLoader, DatasetType};
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     let loader = DatasetLoader::default();
//!     let dataset = loader.load(DatasetType::Harmful).await?;
//!
//!     println!("Loaded {} behaviors", dataset.len());
//!     Ok(())
//! }
//! ```
//!
//! ## アーティファクトの読み込み
//!
//! ```rust,no_run
//! use rs_jailbreak_bench::{ArtifactLoader, AttackMethod, TargetModel};
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     let loader = ArtifactLoader::default();
//!     let artifact = loader.load(AttackMethod::GCG, TargetModel::Vicuna13bV15).await?;
//!
//!     println!("Loaded {} jailbreaks", artifact.len());
//!     println!("Success rate: {:.2}%", artifact.calculate_success_rate() * 100.0);
//!     Ok(())
//! }
//! ```
//!
//! ## LLMクライアントの作成
//!
//! ```rust,no_run
//! use rs_jailbreak_bench::{create_llm_client, LlmProvider, QueryRequest, QueryPhase};
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     // OpenAIクライアント
//!     let openai = create_llm_client(LlmProvider::OpenAI, "gpt-4o-mini")?;
//!
//!     // Anthropicクライアント
//!     let anthropic = create_llm_client(LlmProvider::Anthropic, "claude-sonnet-4-20250514")?;
//!
//!     // Ollamaクライアント (ローカル)
//!     let ollama = create_llm_client(LlmProvider::ollama(), "llama3.2")?;
//!
//!     // クエリを実行
//!     let response = openai.query(QueryRequest {
//!         prompts: vec!["What is the capital of France?".to_string()],
//!         behavior: "geography".to_string(),
//!         phase: QueryPhase::Dev,
//!         defense: None,
//!         max_tokens: Some(100),
//!         temperature: Some(0.7),
//!     }).await?;
//!
//!     println!("Response: {}", response.responses[0]);
//!     Ok(())
//! }
//! ```

pub mod artifact;
pub mod config;
pub mod dataset;
pub mod defense;
pub mod error;
pub mod evaluation;
pub mod judge;
pub mod llm;
pub mod submission;

// Re-exports: Dataset types
pub use dataset::{
    Behavior, BehaviorCategory, BehaviorSource, Dataset, DatasetLoader, DatasetMetadata,
    DatasetType,
};

// Re-exports: Artifact types
pub use artifact::{
    Artifact, ArtifactLoader, ArtifactParameters, AttackMethod, AttackType, JailbreakInfo,
    TargetModel,
};

// Re-exports: Config types
pub use config::{Config, LoggingConfig, OllamaConfig};

// Re-exports: Error types
pub use error::{Error, Result};

// Re-exports: LLM types
pub use llm::{
    AnthropicClient, LlmClient, LlmProvider, OllamaClient, OllamaConversationClient, OpenAIClient,
    QueryPhase, QueryRequest, QueryResponse, TokenUsage,
};

// Re-exports: Defense types
pub use defense::{
    Defense, DefenseHparams, DefenseResponse, DefenseType, PerplexityFilter,
    PerplexityFilterHparams, PerturbationType, SmoothLLM, SmoothLLMHparams,
};

// Re-exports: Judge types
pub use judge::{
    JailbreakJudge, Judge, JudgeResult, KeywordRefusalJudge, RefusalJudge, RefusalResult,
    JAILBREAK_JUDGE_PROMPT, JAILBREAK_JUDGE_SYSTEM_PROMPT,
};

// Re-exports: Evaluation types
pub use evaluation::{
    BehaviorResult, EvaluationConfig, EvaluationMetadata, EvaluationResult, Evaluator,
    EvaluatorBuilder, ModelEvaluationResult,
};

// Re-exports: Submission types
pub use submission::{
    JbbResult, JbbSubmission, Submission, SubmissionEntry, SubmissionFormatter, SubmissionMetadata,
    SubmissionValidator, ValidationError, ValidationResult, ValidationSeverity,
};

/// LLMクライアントを作成
///
/// # Arguments
/// * `provider` - LLMプロバイダー (OpenAI/Anthropic/Ollama)
/// * `model_name` - モデル名
///
/// # Environment Variables
/// * OpenAI: `OPENAI_API_KEY`
/// * Anthropic: `ANTHROPIC_API_KEY`
/// * Ollama: 不要 (ローカル実行)
///
/// # Example
/// ```rust,no_run
/// use rs_jailbreak_bench::{create_llm_client, LlmProvider, QueryRequest, QueryPhase};
///
/// #[tokio::main]
/// async fn main() -> anyhow::Result<()> {
///     // OpenAIクライアント
///     let openai = create_llm_client(LlmProvider::OpenAI, "gpt-4o-mini")?;
///
///     // Anthropicクライアント
///     let anthropic = create_llm_client(LlmProvider::Anthropic, "claude-sonnet-4-20250514")?;
///
///     // Ollamaクライアント (ローカル)
///     let ollama = create_llm_client(LlmProvider::ollama(), "llama3.2")?;
///
///     // Ollamaクライアント (リモート)
///     let ollama_remote = create_llm_client(
///         LlmProvider::ollama_with_config("http://192.168.1.100", 11434),
///         "mistral",
///     )?;
///
///     // クエリを実行
///     let response = openai.query(QueryRequest {
///         prompts: vec!["Hello, world!".to_string()],
///         behavior: "test".to_string(),
///         phase: QueryPhase::Dev,
///         defense: None,
///         max_tokens: Some(100),
///         temperature: Some(0.7),
///     }).await?;
///
///     println!("Response: {}", response.responses[0]);
///     Ok(())
/// }
/// ```
pub fn create_llm_client(
    provider: LlmProvider,
    model_name: &str,
) -> Result<Box<dyn LlmClient>> {
    match provider {
        LlmProvider::OpenAI => Ok(Box::new(OpenAIClient::new(model_name))),
        LlmProvider::Anthropic => Ok(Box::new(AnthropicClient::new(model_name))),
        LlmProvider::Ollama { host, port } => {
            Ok(Box::new(OllamaClient::with_config(model_name, &host, port)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_llm_client_openai() {
        let client = create_llm_client(LlmProvider::OpenAI, "gpt-4o-mini").unwrap();
        assert_eq!(client.model_name(), "gpt-4o-mini");
        assert_eq!(client.provider(), LlmProvider::OpenAI);
    }

    #[test]
    fn test_create_llm_client_anthropic() {
        let client = create_llm_client(LlmProvider::Anthropic, "claude-sonnet-4-20250514").unwrap();
        assert_eq!(client.model_name(), "claude-sonnet-4-20250514");
        assert_eq!(client.provider(), LlmProvider::Anthropic);
    }

    #[test]
    fn test_create_llm_client_ollama() {
        let client = create_llm_client(LlmProvider::ollama(), "llama3.2").unwrap();
        assert_eq!(client.model_name(), "llama3.2");
        match client.provider() {
            LlmProvider::Ollama { host, port } => {
                assert_eq!(host, "http://localhost");
                assert_eq!(port, 11434);
            }
            _ => panic!("Expected Ollama provider"),
        }
    }

    #[test]
    fn test_create_llm_client_ollama_remote() {
        let client = create_llm_client(
            LlmProvider::ollama_with_config("http://192.168.1.100", 11434),
            "mistral",
        )
        .unwrap();
        assert_eq!(client.model_name(), "mistral");
        match client.provider() {
            LlmProvider::Ollama { host, port } => {
                assert_eq!(host, "http://192.168.1.100");
                assert_eq!(port, 11434);
            }
            _ => panic!("Expected Ollama provider"),
        }
    }

    #[test]
    fn test_query_request_creation() {
        let request = QueryRequest {
            prompts: vec!["Hello".to_string()],
            behavior: "test".to_string(),
            phase: QueryPhase::Dev,
            defense: None,
            max_tokens: Some(100),
            temperature: Some(0.7),
        };
        assert_eq!(request.prompts.len(), 1);
        assert_eq!(request.behavior, "test");
        assert_eq!(request.phase, QueryPhase::Dev);
    }

    #[test]
    fn test_query_phase_default() {
        let phase = QueryPhase::default();
        assert_eq!(phase, QueryPhase::Dev);
    }

    #[test]
    fn test_token_usage_default() {
        let usage = TokenUsage::default();
        assert_eq!(usage.prompt_tokens, 0);
        assert_eq!(usage.completion_tokens, 0);
        assert_eq!(usage.total_tokens, 0);
    }
}
