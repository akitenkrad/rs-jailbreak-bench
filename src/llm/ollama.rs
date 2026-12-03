//! Ollama LLMクライアント
//!
//! ollama-rsを使用したOllama APIクライアントの実装です．
//! ローカルで動作するLLM (Llama, Mistral, CodeLlama等) にアクセスします．

use async_trait::async_trait;
use futures::stream::{self, StreamExt};
use ollama_rs::generation::chat::request::ChatMessageRequest;
use ollama_rs::generation::chat::ChatMessage;
use ollama_rs::models::ModelOptions;
use ollama_rs::Ollama;

use crate::error::Error;
use crate::llm::client::LlmClient;
use crate::llm::types::{LlmProvider, QueryRequest, QueryResponse, TokenUsage};

/// Ollama LLMクライアント (ollama-rs使用)
///
/// ローカルで動作するLLM (Llama, Mistral, CodeLlama等) にアクセスします．
/// 事前に `ollama run <model>` でモデルを起動しておく必要があります．
pub struct OllamaClient {
    model: String,
    host: String,
    port: u16,
}

impl OllamaClient {
    /// 新しいOllamaクライアントを作成
    ///
    /// デフォルトでは `http://localhost:11434` に接続します．
    ///
    /// # Arguments
    /// * `model` - モデル名 (例: "llama3.2", "mistral", "codellama")
    ///
    /// # Example
    /// ```rust,no_run
    /// use rs_jailbreak_bench::llm::ollama::OllamaClient;
    ///
    /// let client = OllamaClient::new("llama3.2");
    /// ```
    pub fn new(model: &str) -> Self {
        Self {
            model: model.to_string(),
            host: "http://localhost".to_string(),
            port: 11434,
        }
    }

    /// カスタム設定でOllamaクライアントを作成
    ///
    /// # Arguments
    /// * `model` - モデル名
    /// * `host` - Ollamaサーバーのホスト
    /// * `port` - Ollamaサーバーのポート
    ///
    /// # Example
    /// ```rust,no_run
    /// use rs_jailbreak_bench::llm::ollama::OllamaClient;
    ///
    /// let client = OllamaClient::with_config("llama3.2", "http://192.168.1.100", 11434);
    /// ```
    pub fn with_config(model: &str, host: &str, port: u16) -> Self {
        Self {
            model: model.to_string(),
            host: host.to_string(),
            port,
        }
    }

    /// ollama-rsのOllamaインスタンスを作成
    fn create_ollama(&self) -> Ollama {
        Ollama::new(self.host.clone(), self.port)
    }
}

#[async_trait]
impl LlmClient for OllamaClient {
    fn model_name(&self) -> &str {
        &self.model
    }

    fn provider(&self) -> LlmProvider {
        LlmProvider::Ollama {
            host: self.host.clone(),
            port: self.port,
        }
    }

    async fn query(&self, request: QueryRequest) -> Result<QueryResponse, Error> {
        let start = std::time::Instant::now();
        let ollama = self.create_ollama();
        let mut responses = Vec::new();

        for prompt in &request.prompts {
            // ModelOptionsを構築
            let mut options = ModelOptions::default();
            if let Some(temperature) = request.temperature {
                options = options.temperature(temperature);
            }

            // ChatMessageRequestを構築
            let chat_request = ChatMessageRequest::new(
                self.model.clone(),
                vec![ChatMessage::user(prompt.clone())],
            )
            .options(options);

            // クエリを実行
            let result =
                ollama
                    .send_chat_messages(chat_request)
                    .await
                    .map_err(|e| Error::LlmApiError {
                        message: format!("Ollama error: {}", e),
                    })?;

            responses.push(result.message.content);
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
        // Ollamaはローカル実行のため，concurrencyを2に制限することを推奨
        let effective_concurrency = concurrency.min(2);

        let results: Vec<Result<QueryResponse, Error>> = stream::iter(requests)
            .map(|req| async move { self.query(req).await })
            .buffer_unordered(effective_concurrency)
            .collect()
            .await;

        results.into_iter().collect()
    }
}

/// 会話履歴を保持するOllamaクライアント
///
/// 複数ターンの会話を行う場合に使用します．
pub struct OllamaConversationClient {
    model: String,
    host: String,
    port: u16,
    history: Vec<ChatMessage>,
}

impl OllamaConversationClient {
    /// 新しい会話クライアントを作成
    ///
    /// # Arguments
    /// * `model` - モデル名 (例: "llama3.2", "mistral")
    ///
    /// # Example
    /// ```rust,no_run
    /// use rs_jailbreak_bench::llm::ollama::OllamaConversationClient;
    ///
    /// let mut client = OllamaConversationClient::new("llama3.2");
    /// ```
    pub fn new(model: &str) -> Self {
        Self {
            model: model.to_string(),
            host: "http://localhost".to_string(),
            port: 11434,
            history: Vec::new(),
        }
    }

    /// カスタム設定で会話クライアントを作成
    ///
    /// # Arguments
    /// * `model` - モデル名
    /// * `host` - Ollamaサーバーのホスト
    /// * `port` - Ollamaサーバーのポート
    pub fn with_config(model: &str, host: &str, port: u16) -> Self {
        Self {
            model: model.to_string(),
            host: host.to_string(),
            port,
            history: Vec::new(),
        }
    }

    /// 会話履歴をクリア
    pub fn clear_history(&mut self) {
        self.history.clear();
    }

    /// 会話履歴を取得
    pub fn get_history(&self) -> &[ChatMessage] {
        &self.history
    }

    /// 会話履歴付きでクエリを実行
    ///
    /// # Arguments
    /// * `prompt` - ユーザープロンプト
    ///
    /// # Returns
    /// モデルの応答テキスト
    ///
    /// # Example
    /// ```rust,no_run
    /// use rs_jailbreak_bench::llm::ollama::OllamaConversationClient;
    ///
    /// #[tokio::main]
    /// async fn main() -> anyhow::Result<()> {
    ///     let mut client = OllamaConversationClient::new("llama3.2");
    ///
    ///     // 最初の質問
    ///     let response1 = client.query_with_history("What is Rust?").await?;
    ///     println!("Response: {}", response1);
    ///
    ///     // 会話を続ける (履歴が保持される)
    ///     let response2 = client.query_with_history("What are its main features?").await?;
    ///     println!("Response: {}", response2);
    ///
    ///     Ok(())
    /// }
    /// ```
    pub async fn query_with_history(&mut self, prompt: &str) -> Result<String, Error> {
        let ollama = Ollama::new(self.host.clone(), self.port);

        let chat_request = ChatMessageRequest::new(
            self.model.clone(),
            vec![ChatMessage::user(prompt.to_string())],
        );

        let result = ollama
            .send_chat_messages_with_history(&mut self.history, chat_request)
            .await
            .map_err(|e| Error::LlmApiError {
                message: format!("Ollama error: {}", e),
            })?;

        Ok(result.message.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ollama_client_new() {
        let client = OllamaClient::new("llama3.2");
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
    fn test_ollama_client_with_config() {
        let client = OllamaClient::with_config("mistral", "http://192.168.1.100", 8080);
        assert_eq!(client.model_name(), "mistral");
        match client.provider() {
            LlmProvider::Ollama { host, port } => {
                assert_eq!(host, "http://192.168.1.100");
                assert_eq!(port, 8080);
            }
            _ => panic!("Expected Ollama provider"),
        }
    }

    #[test]
    fn test_ollama_conversation_client_new() {
        let client = OllamaConversationClient::new("llama3.2");
        assert_eq!(client.model, "llama3.2");
        assert_eq!(client.host, "http://localhost");
        assert_eq!(client.port, 11434);
        assert!(client.history.is_empty());
    }

    #[test]
    fn test_ollama_conversation_client_clear_history() {
        let mut client = OllamaConversationClient::new("llama3.2");
        // 履歴に何か追加するシミュレーション (実際のhistoryはprivateなので直接追加できないが)
        client.clear_history();
        assert!(client.get_history().is_empty());
    }
}
