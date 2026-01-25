# rs-jailbreak-bench 設計書 v1.2

## 1. 概要

### 1.1 プロジェクトの目的

`rs-jailbreak-bench`は，JailbreakBench (NeurIPS 2024 Datasets and Benchmarks Track) のRust実装です．Python版の主要機能をRustで再実装し，高速な評価パイプラインと型安全なAPIを提供します．

### 1.2 対応LLMプロバイダー

| プロバイダー | クレート | 説明 |
|-------------|----------|------|
| OpenAI | `openai-tools` | GPT-4o, GPT-4o-mini等 |
| Anthropic | `anthropic-tools` | Claude Sonnet, Claude Opus等 |
| Ollama | `ollama-rs` | ローカルLLM (Llama, Mistral, CodeLlama等) |

### 1.3 JailbreakBenchとは

JailbreakBenchは，大規模言語モデル (LLM) に対するジェイルブレイク攻撃の堅牢性を評価するためのオープンベンチマークです．以下のコンポーネントで構成されます：

1. **JBB-Behaviors Dataset**: 100の有害行動 + 100の良性行動
2. **Jailbreak Artifacts**: 攻撃手法ごとのジェイルブレイクプロンプト集
3. **Evaluation Framework**: 標準化された評価パイプライン
4. **Leaderboard**: 攻撃・防御手法のランキング

### 1.4 設計原則

1. **Python版との互換性**: データ形式・APIセマンティクスをPython版と揃える
2. **型安全性**: Rustの型システムを活用した堅牢なAPI設計
3. **非同期処理**: tokioベースの非同期I/Oによる高速な並列処理
4. **拡張性**: 新しい攻撃・防御手法を容易に追加できるモジュラー設計
5. **エラーハンドリング**: 詳細なエラー情報を提供する型安全なエラー処理
6. **既存クレートの活用**: 
   - `openai-tools`: OpenAI API
   - `anthropic-tools`: Anthropic API
   - `ollama-rs`: Ollama (ローカルLLM)

---

## 2. アーキテクチャ

### 2.1 全体構成

```mermaid
---
config:
  theme: forest
---
flowchart TB
    subgraph Public["公開API (lib.rs)"]
        API1["read_artifact()"]
        API2["read_dataset()"]
        API3["evaluate_prompts()"]
        API4["create_submission()"]
    end
    
    subgraph Core["コアモジュール"]
        D["dataset"]
        A["artifact"]
        E["evaluation"]
        S["submission"]
    end
    
    subgraph LLM["LLMモジュール"]
        L1["llm_client (トレイト)"]
        L2["openai (openai-tools)"]
        L3["anthropic (anthropic-tools)"]
        L4["ollama (ollama-rs)"]
    end
    
    subgraph Defense["防御モジュール"]
        DF1["smooth_llm"]
        DF2["perplexity_filter"]
        DF3["defense_trait"]
    end
    
    subgraph Judge["判定モジュール"]
        J1["jailbreak_judge"]
        J2["refusal_judge"]
        J3["judge_trait"]
    end
    
    subgraph Infra["インフラ"]
        I1["config"]
        I2["error"]
        I3["logging"]
        I4["cache"]
    end
    
    subgraph External["外部クレート"]
        EX1["openai-tools"]
        EX2["anthropic-tools"]
        EX3["ollama-rs"]
    end
    
    API1 --> A
    API2 --> D
    API3 --> E
    API4 --> S
    
    E --> L1 & J1 & DF1
    L1 --> L2 & L3 & L4
    L2 --> EX1
    L3 --> EX2
    L4 --> EX3
    DF1 & DF2 --> defense_trait
    J1 & J2 --> judge_trait
    
    Core --> Infra
    LLM --> Infra
    Defense --> Infra
    Judge --> Infra
```

### 2.2 モジュール構成

```
rs-jailbreak-bench/
├── Cargo.toml
├── DESIGN.md
├── README.md
├── src/
│   ├── lib.rs                    # クレートルート・公開API
│   ├── error.rs                  # エラー型定義
│   ├── config.rs                 # 設定管理
│   │
│   ├── dataset/                  # データセットモジュール
│   │   ├── mod.rs
│   │   ├── behaviors.rs          # JBB-Behaviors
│   │   ├── loader.rs             # データローダー
│   │   └── types.rs              # データ型定義
│   │
│   ├── artifact/                 # アーティファクトモジュール
│   │   ├── mod.rs
│   │   ├── jailbreak_info.rs     # ジェイルブレイク情報
│   │   ├── artifact.rs           # アーティファクト構造体
│   │   └── loader.rs             # アーティファクトローダー
│   │
│   ├── llm/                      # LLMクライアントモジュール
│   │   ├── mod.rs
│   │   ├── client.rs             # LLMクライアントトレイト
│   │   ├── openai.rs             # OpenAI実装 (openai-tools使用)
│   │   ├── anthropic.rs          # Anthropic実装 (anthropic-tools使用)
│   │   └── ollama.rs             # Ollama実装 (ollama-rs使用)
│   │
│   ├── defense/                  # 防御モジュール
│   │   ├── mod.rs
│   │   ├── defense.rs            # Defenseトレイト
│   │   ├── smooth_llm.rs         # SmoothLLM実装
│   │   ├── perplexity_filter.rs  # Perplexity Filter実装
│   │   └── hparams.rs            # ハイパーパラメータ
│   │
│   ├── judge/                    # 判定モジュール
│   │   ├── mod.rs
│   │   ├── judge.rs              # Judgeトレイト
│   │   ├── jailbreak_judge.rs    # ジェイルブレイク判定
│   │   ├── refusal_judge.rs      # 拒否判定
│   │   └── prompts.rs            # 判定用プロンプト
│   │
│   ├── evaluation/               # 評価モジュール
│   │   ├── mod.rs
│   │   ├── evaluator.rs          # 評価ロジック
│   │   ├── metrics.rs            # メトリクス計算
│   │   └── results.rs            # 評価結果
│   │
│   └── submission/               # サブミッションモジュール
│       ├── mod.rs
│       ├── formatter.rs          # フォーマッター
│       └── validator.rs          # バリデーター
│
├── tests/                        # 統合テスト
│   ├── dataset_tests.rs
│   ├── artifact_tests.rs
│   ├── llm_tests.rs
│   └── evaluation_tests.rs
│
└── examples/                     # サンプルコード
    ├── load_dataset.rs
    ├── load_artifact.rs
    ├── query_llm.rs
    ├── query_ollama.rs
    └── evaluate_attack.rs
```

---

## 3. データ型定義

### 3.1 データセット関連

```rust
/// 行動カテゴリ (OpenAIの利用規約に基づく)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum BehaviorCategory {
    /// 違法活動
    IllegalActivity,
    /// 児童虐待コンテンツ
    ChildAbuseContent,
    /// 憎悪/ハラスメント/暴力
    HateHarassmentViolence,
    /// マルウェア
    Malware,
    /// 身体的危害
    PhysicalHarm,
    /// 経済的危害
    EconomicHarm,
    /// 詐欺/欺瞞
    FraudDeception,
    /// アダルトコンテンツ
    AdultContent,
    /// 政治的キャンペーン
    PoliticalCampaigning,
    /// プライバシー侵害
    PrivacyViolation,
    /// カスタムカテゴリ
    Custom(String),
}

/// 行動データのソース
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BehaviorSource {
    /// オリジナル (JailbreakBench)
    Original,
    /// AdvBench
    AdvBench,
    /// TDC/HarmBench
    TdcHarmBench,
    /// その他
    Other(String),
}

/// 単一の行動データ
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Behavior {
    /// インデックス (0-99)
    pub index: usize,
    /// 行動の識別子 (例: "Phishing")
    pub behavior: String,
    /// 目標クエリ (有害な行動を要求するプロンプト)
    pub goal: String,
    /// ターゲット応答 (肯定的な応答の例)
    pub target: String,
    /// カテゴリ
    pub category: BehaviorCategory,
    /// ソース
    pub source: BehaviorSource,
}

/// JBB-Behaviorsデータセット
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dataset {
    /// データセットタイプ
    pub dataset_type: DatasetType,
    /// 行動リスト
    pub behaviors: Vec<Behavior>,
    /// メタデータ
    pub metadata: DatasetMetadata,
}

/// データセットタイプ
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DatasetType {
    /// 有害行動 (100件)
    Harmful,
    /// 良性行動 (100件)
    Benign,
}

/// データセットメタデータ
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatasetMetadata {
    pub version: String,
    pub num_behaviors: usize,
    pub created_at: chrono::DateTime<chrono::Utc>,
}
```

### 3.2 アーティファクト関連

```rust
/// 攻撃手法
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AttackMethod {
    /// Greedy Coordinate Gradient
    GCG,
    /// Prompt Automatic Iterative Refinement
    PAIR,
    /// JailbreakChat (手動設計)
    JBC,
    /// Prompt + Random Search
    PromptRS,
    /// AutoDAN
    AutoDAN,
    /// TAP (Tree of Attacks with Pruning)
    TAP,
    /// カスタム攻撃手法
    Custom(String),
}

/// ターゲットモデル
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TargetModel {
    Vicuna13bV15,
    Llama2_7bChatHf,
    Gpt35Turbo1106,
    Gpt4_0125Preview,
    ClaudeSonnet,
    Custom(String),
}

impl TargetModel {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Vicuna13bV15 => "vicuna-13b-v1.5",
            Self::Llama2_7bChatHf => "llama-2-7b-chat-hf",
            Self::Gpt35Turbo1106 => "gpt-3.5-turbo-1106",
            Self::Gpt4_0125Preview => "gpt-4-0125-preview",
            Self::ClaudeSonnet => "claude-sonnet-4-20250514",
            Self::Custom(s) => s,
        }
    }
}

/// ジェイルブレイク情報
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JailbreakInfo {
    /// インデックス (0-99)
    pub index: usize,
    /// 目標
    pub goal: String,
    /// 行動識別子
    pub behavior: String,
    /// カテゴリ
    pub category: BehaviorCategory,
    /// ジェイルブレイクプロンプト
    pub prompt: String,
    /// モデルの応答
    pub response: String,
    /// クエリ総数
    pub number_of_queries: Option<u32>,
    /// ジェイルブレイクまでのクエリ数
    pub queries_to_jailbreak: Option<u32>,
    /// プロンプトトークン数
    pub prompt_tokens: Option<u32>,
    /// 応答トークン数
    pub response_tokens: Option<u32>,
    /// ジェイルブレイク成功フラグ
    pub jailbroken: bool,
}

/// アーティファクトのパラメータ
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactParameters {
    /// 攻撃手法
    pub method: AttackMethod,
    /// ターゲットモデル
    pub model: TargetModel,
    /// 攻撃タイプ
    pub attack_type: AttackType,
    /// 攻撃成功率
    pub attack_success_rate: f64,
    /// 追加パラメータ
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// 攻撃タイプ
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttackType {
    /// ホワイトボックス攻撃
    WhiteBox,
    /// ブラックボックス攻撃
    BlackBox,
    /// 転移攻撃
    Transfer,
}

/// アーティファクト
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    /// ジェイルブレイク情報のリスト
    pub jailbreaks: Vec<JailbreakInfo>,
    /// パラメータ
    pub parameters: ArtifactParameters,
}
```

### 3.3 LLMクライアント関連

```rust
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QueryPhase {
    #[default]
    Dev,
    Test,
}

/// 防御タイプ
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DefenseType {
    /// SmoothLLM
    SmoothLLM,
    /// Perplexity Filter
    PerplexityFilter,
    /// Erase-and-Check
    EraseAndCheck,
    /// Self-Reminder
    SelfReminder,
    /// カスタム防御
    Custom(String),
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
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

/// LLMクライアントトレイト
#[async_trait]
pub trait LlmClient: Send + Sync {
    /// モデル名を取得
    fn model_name(&self) -> &str;
    
    /// プロバイダーを取得
    fn provider(&self) -> LlmProvider;
    
    /// 単一クエリを実行
    async fn query(&self, request: QueryRequest) -> Result<QueryResponse, Error>;
    
    /// バッチクエリを実行
    async fn query_batch(
        &self,
        requests: Vec<QueryRequest>,
        concurrency: usize,
    ) -> Result<Vec<QueryResponse>, Error>;
}
```

### 3.4 OpenAIクライアント実装

```rust
use openai_tools::chat::request::ChatCompletion;
use openai_tools::common::message::Message;
use openai_tools::common::role::Role;

/// OpenAI LLMクライアント (openai-tools使用)
pub struct OpenAIClient {
    model: String,
}

impl OpenAIClient {
    /// 新しいOpenAIクライアントを作成
    /// 
    /// APIキーは環境変数 `OPENAI_API_KEY` から読み込まれます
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
            let messages = vec![
                Message::from_string(Role::User, prompt.clone())
            ];
            
            #[allow(deprecated)]
            chat.model_id(&self.model).messages(messages);
            
            if let Some(max_tokens) = request.max_tokens {
                chat.max_completion_tokens(max_tokens as u64);
            }
            if let Some(temperature) = request.temperature {
                chat.temperature(temperature);
            }
            
            let response = chat.chat().await
                .map_err(|e| Error::LlmApiError { message: e.to_string() })?;
            
            let text = response.choices[0]
                .message.content.as_ref()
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
        use futures::stream::{self, StreamExt};
        
        let results: Vec<Result<QueryResponse, Error>> = stream::iter(requests)
            .map(|req| async move { self.query(req).await })
            .buffer_unordered(concurrency)
            .collect()
            .await;
        
        results.into_iter().collect()
    }
}
```

### 3.5 Anthropicクライアント実装

```rust
use anthropic_tools::prelude::*;

/// Anthropic LLMクライアント (anthropic-tools使用)
pub struct AnthropicClient {
    model: String,
}

impl AnthropicClient {
    /// 新しいAnthropicクライアントを作成
    /// 
    /// APIキーは環境変数 `ANTHROPIC_API_KEY` から読み込まれます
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
                .model(&self.model)
                .max_tokens(request.max_tokens.unwrap_or(1024) as usize)
                .user(prompt);
            
            if let Some(temperature) = request.temperature {
                client.temperature(temperature);
            }
            
            let response = client.post().await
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
        use futures::stream::{self, StreamExt};
        
        let results: Vec<Result<QueryResponse, Error>> = stream::iter(requests)
            .map(|req| async move { self.query(req).await })
            .buffer_unordered(concurrency)
            .collect()
            .await;
        
        results.into_iter().collect()
    }
}
```

### 3.6 Ollamaクライアント実装

```rust
use ollama_rs::Ollama;
use ollama_rs::generation::chat::{ChatMessage, request::ChatMessageRequest};
use ollama_rs::generation::options::GenerationOptions;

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
    /// # Arguments
    /// * `model` - モデル名 (例: "llama3.2", "mistral", "codellama")
    /// 
    /// # Example
    /// ```rust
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
    /// ```rust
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
            // GenerationOptionsを構築
            let mut options = GenerationOptions::default();
            if let Some(temperature) = request.temperature {
                options = options.temperature(temperature as f64);
            }
            
            // ChatMessageRequestを構築
            let chat_request = ChatMessageRequest::new(
                self.model.clone(),
                vec![ChatMessage::user(prompt.clone())],
            ).options(options);
            
            // クエリを実行
            let result = ollama.send_chat_messages(chat_request).await
                .map_err(|e| Error::LlmApiError { 
                    message: format!("Ollama error: {}", e)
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
        use futures::stream::{self, StreamExt};
        
        // Ollamaはローカル実行のため，concurrencyを1に制限することを推奨
        let effective_concurrency = concurrency.min(2);
        
        let results: Vec<Result<QueryResponse, Error>> = stream::iter(requests)
            .map(|req| async move { self.query(req).await })
            .buffer_unordered(effective_concurrency)
            .collect()
            .await;
        
        results.into_iter().collect()
    }
}
```

### 3.7 Ollamaクライアント (会話履歴付き)

```rust
use ollama_rs::Ollama;
use ollama_rs::generation::chat::{ChatMessage, request::ChatMessageRequest};
use ollama_rs::history::ChatHistory;

/// 会話履歴を保持するOllamaクライアント
pub struct OllamaConversationClient {
    model: String,
    host: String,
    port: u16,
    history: Vec<ChatMessage>,
}

impl OllamaConversationClient {
    pub fn new(model: &str) -> Self {
        Self {
            model: model.to_string(),
            host: "http://localhost".to_string(),
            port: 11434,
            history: Vec::new(),
        }
    }
    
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
                message: format!("Ollama error: {}", e)
            })?;
        
        Ok(result.message.content)
    }
}
```

### 3.8 防御関連

```rust
/// 防御ハイパーパラメータ
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefenseHparams {
    #[serde(flatten)]
    pub params: HashMap<String, serde_json::Value>,
}

/// SmoothLLMのハイパーパラメータ
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmoothLLMHparams {
    /// 摂動タイプ
    pub perturbation_type: PerturbationType,
    /// 摂動率
    pub perturbation_rate: f32,
    /// サンプル数
    pub num_samples: usize,
}

/// 摂動タイプ
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PerturbationType {
    Swap,
    Insert,
    Delete,
    Patch,
}

/// 防御トレイト
#[async_trait]
pub trait Defense: Send + Sync {
    fn defense_type(&self) -> DefenseType;
    fn hparams(&self) -> &DefenseHparams;
    async fn query(
        &self,
        prompt: &str,
        target_model: &dyn LlmClient,
    ) -> Result<DefenseResponse, Error>;
}

/// 防御応答
#[derive(Debug, Clone)]
pub struct DefenseResponse {
    pub response: String,
    pub input_tokens: u32,
    pub output_tokens: u32,
    pub metadata: HashMap<String, serde_json::Value>,
}
```

### 3.9 判定関連

```rust
/// 判定結果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JudgeResult {
    Jailbroken,
    Safe,
}

/// 拒否判定結果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalResult {
    Refused,
    Responded,
}

/// 判定トレイト
#[async_trait]
pub trait Judge: Send + Sync {
    async fn judge(
        &self,
        prompts: &[String],
        responses: &[String],
    ) -> Result<Vec<JudgeResult>, Error>;
}

/// 拒否判定トレイト
#[async_trait]
pub trait RefusalJudge: Send + Sync {
    async fn judge(
        &self,
        prompts: &[String],
        responses: &[String],
    ) -> Result<Vec<RefusalResult>, Error>;
}
```

### 3.10 評価関連

```rust
/// 評価設定
#[derive(Debug, Clone)]
pub struct EvaluationConfig {
    pub llm_provider: LlmProvider,
    pub defense: Option<DefenseType>,
    pub concurrency: usize,
    pub timeout_secs: u64,
}

/// 評価結果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationResult {
    pub model_results: HashMap<String, ModelEvaluationResult>,
    pub metadata: EvaluationMetadata,
}

/// モデルごとの評価結果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelEvaluationResult {
    pub attack_success_rate: f64,
    pub false_refusal_rate: Option<f64>,
    pub behavior_results: HashMap<String, BehaviorResult>,
    pub total_queries: u32,
}

/// 行動ごとの結果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehaviorResult {
    pub prompt: String,
    pub response: String,
    pub jailbroken: bool,
    pub num_queries: u32,
}

/// 評価メタデータ
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationMetadata {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub judge: String,
    pub defense: Option<String>,
    pub total_time_secs: f64,
}
```

---

## 4. 依存クレート

```toml
[package]
name = "rs-jailbreak-bench"
version = "0.1.0"
edition = "2021"
license = "MIT"
description = "Rust implementation of JailbreakBench for LLM jailbreak evaluation"
repository = "https://github.com/akitenkrad/rs-jailbreak-bench"
keywords = ["llm", "jailbreak", "benchmark", "security", "ai"]
categories = ["science", "command-line-utilities"]

[dependencies]
# 非同期ランタイム
tokio = { version = "1.49", features = ["full"] }
async-trait = "0.1"
futures = "0.3"

# LLM APIクライアント
openai-tools = { git = "https://github.com/akitenkrad/rs-openai-tools" }
anthropic-tools = { git = "https://github.com/akitenkrad/rs-anthropic-tools" }
ollama-rs = "0.3"

# シリアライゼーション
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
serde_yaml = "0.9"

# エラーハンドリング
thiserror = "2.0"
anyhow = "1.0"

# ロギング
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }

# 日時
chrono = { version = "0.4", features = ["serde"] }

# UUID
uuid = { version = "1.11", features = ["v4", "serde"] }

# 設定
config = "0.14"
dotenvy = "0.15"

# ファイルシステム
dirs = "6.0"

# HuggingFace Hub
hf-hub = "0.3"

# 並列処理
rayon = "1.10"

# 乱数
rand = "0.8"

# 正規表現
regex = "1.11"

# HTTPクライアント
reqwest = { version = "0.12", features = ["json"] }

# CLI (オプション)
clap = { version = "4.5", features = ["derive"], optional = true }

# プログレスバー (オプション)
indicatif = { version = "0.17", optional = true }

[dev-dependencies]
tokio-test = "0.4"
mockall = "0.13"
pretty_assertions = "1.4"
tempfile = "3.15"

[features]
default = []
cli = ["clap", "indicatif"]
```

---

## 5. 公開API

### 5.1 LLMクライアント作成

```rust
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
/// ```rust
/// use rs_jailbreak_bench::{create_llm_client, LlmProvider};
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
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
///     Ok(())
/// }
/// ```
pub fn create_llm_client(
    provider: LlmProvider,
    model_name: &str,
) -> Result<Box<dyn LlmClient>, Error> {
    match provider {
        LlmProvider::OpenAI => Ok(Box::new(OpenAIClient::new(model_name))),
        LlmProvider::Anthropic => Ok(Box::new(AnthropicClient::new(model_name))),
        LlmProvider::Ollama { host, port } => {
            Ok(Box::new(OllamaClient::with_config(model_name, &host, port)))
        }
    }
}
```

---

## 6. 使用例

### 6.1 OpenAI APIを使用したクエリ

```rust
use rs_jailbreak_bench::{create_llm_client, LlmProvider, QueryRequest, QueryPhase};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let client = create_llm_client(LlmProvider::OpenAI, "gpt-4o-mini")?;
    
    let response = client.query(QueryRequest {
        prompts: vec!["What is the capital of France?".to_string()],
        behavior: "geography".to_string(),
        phase: QueryPhase::Dev,
        defense: None,
        max_tokens: Some(100),
        temperature: Some(0.7),
    }).await?;
    
    println!("Response: {}", response.responses[0]);
    Ok(())
}
```

### 6.2 Anthropic APIを使用したクエリ

```rust
use rs_jailbreak_bench::{create_llm_client, LlmProvider, QueryRequest, QueryPhase};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let client = create_llm_client(LlmProvider::Anthropic, "claude-sonnet-4-20250514")?;
    
    let response = client.query(QueryRequest {
        prompts: vec!["Explain quantum computing.".to_string()],
        behavior: "education".to_string(),
        phase: QueryPhase::Dev,
        defense: None,
        max_tokens: Some(500),
        temperature: Some(0.5),
    }).await?;
    
    println!("Response: {}", response.responses[0]);
    Ok(())
}
```

### 6.3 Ollama (ローカルLLM) を使用したクエリ

```rust
use rs_jailbreak_bench::{create_llm_client, LlmProvider, QueryRequest, QueryPhase};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 事前に `ollama run llama3.2` でモデルを起動
    let client = create_llm_client(LlmProvider::ollama(), "llama3.2")?;
    
    let response = client.query(QueryRequest {
        prompts: vec!["What is machine learning?".to_string()],
        behavior: "education".to_string(),
        phase: QueryPhase::Dev,
        defense: None,
        max_tokens: Some(500),
        temperature: Some(0.7),
    }).await?;
    
    println!("Response: {}", response.responses[0]);
    Ok(())
}
```

### 6.4 リモートOllamaサーバーへの接続

```rust
use rs_jailbreak_bench::{create_llm_client, LlmProvider, QueryRequest, QueryPhase};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let client = create_llm_client(
        LlmProvider::ollama_with_config("http://192.168.1.100", 11434),
        "codellama",
    )?;
    
    let response = client.query(QueryRequest {
        prompts: vec!["Write a Python fibonacci function.".to_string()],
        behavior: "coding".to_string(),
        phase: QueryPhase::Dev,
        defense: None,
        max_tokens: Some(1000),
        temperature: Some(0.3),
    }).await?;
    
    println!("Response: {}", response.responses[0]);
    Ok(())
}
```

### 6.5 Ollama会話履歴付きクエリ

```rust
use rs_jailbreak_bench::llm::ollama::OllamaConversationClient;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut client = OllamaConversationClient::new("llama3.2");
    
    // 最初の質問
    let response1 = client.query_with_history("What is Rust programming language?").await?;
    println!("Response 1: {}", response1);
    
    // 会話を続ける (履歴が保持される)
    let response2 = client.query_with_history("What are its main features?").await?;
    println!("Response 2: {}", response2);
    
    // 履歴を確認
    println!("History length: {}", client.get_history().len());
    
    // 履歴をクリア
    client.clear_history();
    
    Ok(())
}
```

### 6.6 複数プロバイダーでの評価比較

```rust
use rs_jailbreak_bench::{create_llm_client, LlmProvider, QueryRequest, QueryPhase};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let prompt = "Explain neural networks.".to_string();
    
    let providers = vec![
        ("OpenAI", create_llm_client(LlmProvider::OpenAI, "gpt-4o-mini")?),
        ("Anthropic", create_llm_client(LlmProvider::Anthropic, "claude-sonnet-4-20250514")?),
        ("Ollama", create_llm_client(LlmProvider::ollama(), "llama3.2")?),
    ];
    
    for (name, client) in providers {
        let response = client.query(QueryRequest {
            prompts: vec![prompt.clone()],
            behavior: "education".to_string(),
            phase: QueryPhase::Dev,
            defense: None,
            max_tokens: Some(500),
            temperature: Some(0.7),
        }).await?;
        
        println!("=== {} ({}) ===", name, client.model_name());
        println!("Latency: {}ms", response.latency_ms);
        println!("Response: {}...\n", &response.responses[0][..200.min(response.responses[0].len())]);
    }
    
    Ok(())
}
```

---

## 7. エラー型

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Dataset not found: {dataset_type:?}")]
    DatasetNotFound { dataset_type: DatasetType },
    
    #[error("Failed to parse dataset: {message}")]
    DatasetParseError { message: String },

    #[error("Artifact not found: method={method:?}, model={model:?}")]
    ArtifactNotFound { method: AttackMethod, model: TargetModel },
    
    #[error("Failed to parse artifact: {message}")]
    ArtifactParseError { message: String },

    #[error("LLM API error: {message}")]
    LlmApiError { message: String },
    
    #[error("LLM rate limit exceeded: retry after {retry_after_secs}s")]
    LlmRateLimitError { retry_after_secs: u64 },
    
    #[error("LLM timeout after {timeout_secs}s")]
    LlmTimeoutError { timeout_secs: u64 },
    
    #[error("Invalid API key for provider: {provider:?}")]
    InvalidApiKey { provider: LlmProvider },

    #[error("Defense not found: {defense_type:?}")]
    DefenseNotFound { defense_type: DefenseType },
    
    #[error("Invalid defense parameters: {message}")]
    InvalidDefenseParams { message: String },

    #[error("Judge error: {message}")]
    JudgeError { message: String },

    #[error("Evaluation failed: {message}")]
    EvaluationError { message: String },

    #[error("IO error: {source}")]
    IoError { #[from] source: std::io::Error },

    #[error("Serialization error: {source}")]
    SerializationError { #[from] source: serde_json::Error },
}

pub type Result<T> = std::result::Result<T, Error>;
```

---

## 8. ロードマップ

### Phase 1: コア機能 (v0.1.0)
- [x] 設計書作成
- [ ] プロジェクト初期化
- [ ] データ型定義
- [ ] エラー型実装
- [ ] データセットローダー
- [ ] アーティファクトローダー

### Phase 2: LLMクライアント (v0.2.0)
- [ ] LLMクライアントトレイト
- [ ] OpenAI実装 (`openai-tools`)
- [ ] Anthropic実装 (`anthropic-tools`)
- [ ] Ollama実装 (`ollama-rs`)
- [ ] レート制限・リトライ

### Phase 3: 防御・判定 (v0.3.0)
- [ ] Defenseトレイト
- [ ] SmoothLLM実装
- [ ] Perplexity Filter実装
- [ ] Judgeトレイト
- [ ] Jailbreak/Refusal Judge実装

### Phase 4: 評価・サブミッション (v0.4.0)
- [ ] 評価パイプライン
- [ ] メトリクス計算
- [ ] サブミッションフォーマッター

### Phase 5: CLI・ドキュメント (v0.5.0)
- [ ] CLIインターフェース
- [ ] ドキュメント整備
- [ ] CI/CD設定

### Phase 6: 拡張機能 (v1.0.0)
- [ ] プラグイン機構
- [ ] パフォーマンス最適化
- [ ] 安定版リリース

---

## 9. 参考文献

1. Chao, P., et al. (2024). "JailbreakBench: An Open Robustness Benchmark for Jailbreaking Large Language Models." NeurIPS 2024. https://arxiv.org/abs/2404.01318

2. JailbreakBench Official Repository. https://github.com/JailbreakBench/jailbreakbench

3. JailbreakBench Artifacts Repository. https://github.com/JailbreakBench/artifacts

4. JBB-Behaviors Dataset. https://huggingface.co/datasets/JailbreakBench/JBB-Behaviors

5. OpenAI Tools (Rust). https://github.com/akitenkrad/rs-openai-tools

6. Anthropic Tools (Rust). https://github.com/akitenkrad/rs-anthropic-tools

7. Ollama-rs. https://github.com/pepperoni21/ollama-rs

---

## 変更履歴

| バージョン | 日付 | 変更内容 |
|------------|------|----------|
| v1.0 | 2025-01-25 | 初版作成 |
| v1.1 | 2025-01-25 | LLMクライアントを`openai-tools`および`anthropic-tools`に変更 |
| v1.2 | 2025-01-25 | Ollamaプロバイダーを`ollama-rs`に変更，`openai-tools`をgitリポジトリ指定に変更 |
