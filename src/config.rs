//! 設定管理
//!
//! rs-jailbreak-benchの設定を管理します．

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::error::{Error, Result};

/// アプリケーション設定
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// キャッシュディレクトリ
    pub cache_dir: PathBuf,
    /// HuggingFace Hubのトークン (オプション)
    pub hf_token: Option<String>,
    /// OpenAI APIキー (オプション)
    pub openai_api_key: Option<String>,
    /// Anthropic APIキー (オプション)
    pub anthropic_api_key: Option<String>,
    /// Ollamaサーバー設定
    pub ollama: OllamaConfig,
    /// ロギング設定
    pub logging: LoggingConfig,
}

/// Ollama設定
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OllamaConfig {
    /// Ollamaサーバーのホスト
    pub host: String,
    /// Ollamaサーバーのポート
    pub port: u16,
}

/// ロギング設定
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// ログレベル
    pub level: String,
    /// ファイル出力の有効化
    pub file_output: bool,
    /// ログファイルパス
    pub log_file: Option<PathBuf>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            cache_dir: default_cache_dir(),
            hf_token: None,
            openai_api_key: None,
            anthropic_api_key: None,
            ollama: OllamaConfig::default(),
            logging: LoggingConfig::default(),
        }
    }
}

impl Default for OllamaConfig {
    fn default() -> Self {
        Self {
            host: "http://localhost".to_string(),
            port: 11434,
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            file_output: false,
            log_file: None,
        }
    }
}

impl Config {
    /// 環境変数から設定を読み込む
    pub fn from_env() -> Result<Self> {
        // .envファイルを読み込む (存在しない場合は無視)
        let _ = dotenvy::dotenv();

        let mut config = Self::default();

        // 環境変数から値を取得
        if let Ok(token) = std::env::var("HF_TOKEN") {
            config.hf_token = Some(token);
        }
        if let Ok(key) = std::env::var("OPENAI_API_KEY") {
            config.openai_api_key = Some(key);
        }
        if let Ok(key) = std::env::var("ANTHROPIC_API_KEY") {
            config.anthropic_api_key = Some(key);
        }
        if let Ok(host) = std::env::var("OLLAMA_HOST") {
            config.ollama.host = host;
        }
        if let Ok(port) = std::env::var("OLLAMA_PORT") {
            config.ollama.port = port.parse().map_err(|_| Error::ConfigError {
                message: "Invalid OLLAMA_PORT value".to_string(),
            })?;
        }
        if let Ok(level) = std::env::var("LOG_LEVEL") {
            config.logging.level = level;
        }
        if let Ok(cache_dir) = std::env::var("JAILBREAK_BENCH_CACHE_DIR") {
            config.cache_dir = PathBuf::from(cache_dir);
        }

        Ok(config)
    }

    /// 設定ファイルから読み込む
    pub fn from_file(path: &std::path::Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Self = serde_yaml::from_str(&content).map_err(|e| Error::ConfigError {
            message: format!("Failed to parse config file: {}", e),
        })?;
        Ok(config)
    }

    /// 設定をファイルに保存
    pub fn save_to_file(&self, path: &std::path::Path) -> Result<()> {
        let content = serde_yaml::to_string(self).map_err(|e| Error::ConfigError {
            message: format!("Failed to serialize config: {}", e),
        })?;
        std::fs::write(path, content)?;
        Ok(())
    }
}

/// デフォルトのキャッシュディレクトリを取得
fn default_cache_dir() -> PathBuf {
    dirs::cache_dir()
        .map(|p| p.join("rs-jailbreak-bench"))
        .unwrap_or_else(|| PathBuf::from(".cache/rs-jailbreak-bench"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert!(config.hf_token.is_none());
        assert!(config.openai_api_key.is_none());
        assert!(config.anthropic_api_key.is_none());
        assert_eq!(config.ollama.host, "http://localhost");
        assert_eq!(config.ollama.port, 11434);
        assert_eq!(config.logging.level, "info");
    }

    #[test]
    fn test_ollama_config_default() {
        let config = OllamaConfig::default();
        assert_eq!(config.host, "http://localhost");
        assert_eq!(config.port, 11434);
    }
}
