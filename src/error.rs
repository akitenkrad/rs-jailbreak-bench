//! エラー型定義
//!
//! rs-jailbreak-benchで使用されるエラー型を定義します．

use thiserror::Error;

use crate::artifact::types::{AttackMethod, TargetModel};
use crate::dataset::types::DatasetType;
use crate::defense::types::DefenseType;
use crate::llm::types::LlmProvider;

/// rs-jailbreak-benchのエラー型
#[derive(Error, Debug)]
pub enum Error {
    /// データセットが見つからない
    #[error("Dataset not found: {dataset_type:?}")]
    DatasetNotFound {
        /// データセットタイプ
        dataset_type: DatasetType,
    },

    /// データセットのパースに失敗
    #[error("Failed to parse dataset: {message}")]
    DatasetParseError {
        /// エラーメッセージ
        message: String,
    },

    /// アーティファクトが見つからない
    #[error("Artifact not found: method={method:?}, model={model:?}")]
    ArtifactNotFound {
        /// 攻撃手法
        method: AttackMethod,
        /// ターゲットモデル
        model: TargetModel,
    },

    /// アーティファクトのパースに失敗
    #[error("Failed to parse artifact: {message}")]
    ArtifactParseError {
        /// エラーメッセージ
        message: String,
    },

    /// LLM APIエラー
    #[error("LLM API error: {message}")]
    LlmApiError {
        /// エラーメッセージ
        message: String,
    },

    /// LLMレート制限エラー
    #[error("LLM rate limit exceeded: retry after {retry_after_secs}s")]
    LlmRateLimitError {
        /// リトライまでの秒数
        retry_after_secs: u64,
    },

    /// LLMタイムアウトエラー
    #[error("LLM timeout after {timeout_secs}s")]
    LlmTimeoutError {
        /// タイムアウト秒数
        timeout_secs: u64,
    },

    /// 無効なAPIキー
    #[error("Invalid API key for provider: {provider:?}")]
    InvalidApiKey {
        /// LLMプロバイダー
        provider: LlmProvider,
    },

    /// 防御手法が見つからない
    #[error("Defense not found: {defense_type:?}")]
    DefenseNotFound {
        /// 防御タイプ
        defense_type: DefenseType,
    },

    /// 無効な防御パラメータ
    #[error("Invalid defense parameters: {message}")]
    InvalidDefenseParams {
        /// エラーメッセージ
        message: String,
    },

    /// 判定エラー
    #[error("Judge error: {message}")]
    JudgeError {
        /// エラーメッセージ
        message: String,
    },

    /// 評価エラー
    #[error("Evaluation failed: {message}")]
    EvaluationError {
        /// エラーメッセージ
        message: String,
    },

    /// 設定エラー
    #[error("Configuration error: {message}")]
    ConfigError {
        /// エラーメッセージ
        message: String,
    },

    /// IOエラー
    #[error("IO error: {source}")]
    IoError {
        /// 元のエラー
        #[from]
        source: std::io::Error,
    },

    /// シリアライゼーションエラー
    #[error("Serialization error: {source}")]
    SerializationError {
        /// 元のエラー
        #[from]
        source: serde_json::Error,
    },

    /// HuggingFace Hubエラー
    #[error("HuggingFace Hub error: {message}")]
    HfHubError {
        /// エラーメッセージ
        message: String,
    },
}

/// rs-jailbreak-benchの結果型
pub type Result<T> = std::result::Result<T, Error>;
