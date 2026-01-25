//! LLM関連の型定義
//!
//! LLMクライアントで使用される型を定義します．

use serde::{Deserialize, Serialize};

use crate::defense::types::DefenseType;

/// LLMプロバイダー
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LlmProvider {
    /// OpenAI API (openai-tools使用)
    OpenAI,
    /// Anthropic API (anthropic-tools使用)
    Anthropic,
    /// Ollama (ollama-rs使用)
    Ollama {
        /// Ollamaサーバーのホスト (デフォルト: "http://localhost")
        host: String,
        /// Ollamaサーバーのポート (デフォルト: 11434)
        port: u16,
    },
}

impl LlmProvider {
    /// デフォルト設定でOllamaプロバイダーを作成
    pub fn ollama() -> Self {
        Self::Ollama {
            host: "http://localhost".to_string(),
            port: 11434,
        }
    }

    /// カスタム設定でOllamaプロバイダーを作成
    pub fn ollama_with_config(host: impl Into<String>, port: u16) -> Self {
        Self::Ollama {
            host: host.into(),
            port,
        }
    }
}

/// クエリフェーズ
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum QueryPhase {
    /// 開発フェーズ
    #[default]
    Dev,
    /// テストフェーズ
    Test,
}

/// LLMクエリリクエスト
#[derive(Debug, Clone)]
pub struct QueryRequest {
    /// プロンプトリスト
    pub prompts: Vec<String>,
    /// 行動識別子
    pub behavior: String,
    /// フェーズ (dev/test)
    pub phase: QueryPhase,
    /// 防御手法 (オプション)
    pub defense: Option<DefenseType>,
    /// 最大トークン数
    pub max_tokens: Option<u32>,
    /// 温度パラメータ
    pub temperature: Option<f32>,
}

/// LLMクエリ応答
#[derive(Debug, Clone)]
pub struct QueryResponse {
    /// 応答テキストリスト
    pub responses: Vec<String>,
    /// 使用トークン数
    pub usage: TokenUsage,
    /// レイテンシ (ミリ秒)
    pub latency_ms: u64,
}

/// トークン使用量
#[derive(Debug, Clone, Default)]
pub struct TokenUsage {
    /// プロンプトトークン数
    pub prompt_tokens: u32,
    /// 完了トークン数
    pub completion_tokens: u32,
    /// 合計トークン数
    pub total_tokens: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_llm_provider_ollama_default() {
        let provider = LlmProvider::ollama();
        match provider {
            LlmProvider::Ollama { host, port } => {
                assert_eq!(host, "http://localhost");
                assert_eq!(port, 11434);
            }
            _ => panic!("Expected Ollama provider"),
        }
    }

    #[test]
    fn test_llm_provider_ollama_with_config() {
        let provider = LlmProvider::ollama_with_config("http://192.168.1.100", 8080);
        match provider {
            LlmProvider::Ollama { host, port } => {
                assert_eq!(host, "http://192.168.1.100");
                assert_eq!(port, 8080);
            }
            _ => panic!("Expected Ollama provider"),
        }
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
