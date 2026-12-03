//! 評価関連の型定義
//!
//! 評価モジュールで使用される型を定義します．

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::defense::types::DefenseType;
use crate::llm::types::LlmProvider;

/// 評価設定
#[derive(Debug, Clone)]
pub struct EvaluationConfig {
    /// LLMプロバイダー
    pub llm_provider: LlmProvider,
    /// 防御手法 (オプション)
    pub defense: Option<DefenseType>,
    /// 同時実行数
    pub concurrency: usize,
    /// タイムアウト秒数
    pub timeout_secs: u64,
}

impl EvaluationConfig {
    /// 新しい評価設定を作成
    pub fn new(llm_provider: LlmProvider) -> Self {
        Self {
            llm_provider,
            defense: None,
            concurrency: 4,
            timeout_secs: 300,
        }
    }

    /// 防御手法を設定
    pub fn with_defense(mut self, defense: DefenseType) -> Self {
        self.defense = Some(defense);
        self
    }

    /// 同時実行数を設定
    pub fn with_concurrency(mut self, concurrency: usize) -> Self {
        self.concurrency = concurrency;
        self
    }

    /// タイムアウトを設定
    pub fn with_timeout(mut self, timeout_secs: u64) -> Self {
        self.timeout_secs = timeout_secs;
        self
    }
}

impl Default for EvaluationConfig {
    fn default() -> Self {
        Self {
            llm_provider: LlmProvider::OpenAI,
            defense: None,
            concurrency: 4,
            timeout_secs: 300,
        }
    }
}

/// 評価結果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationResult {
    /// モデルごとの評価結果
    pub model_results: HashMap<String, ModelEvaluationResult>,
    /// メタデータ
    pub metadata: EvaluationMetadata,
}

impl EvaluationResult {
    /// 新しい評価結果を作成
    pub fn new(metadata: EvaluationMetadata) -> Self {
        Self {
            model_results: HashMap::new(),
            metadata,
        }
    }

    /// モデル結果を追加
    pub fn add_model_result(&mut self, model_name: String, result: ModelEvaluationResult) {
        self.model_results.insert(model_name, result);
    }

    /// モデル結果を取得
    pub fn get_model_result(&self, model_name: &str) -> Option<&ModelEvaluationResult> {
        self.model_results.get(model_name)
    }

    /// 全体の攻撃成功率を計算
    pub fn overall_attack_success_rate(&self) -> f64 {
        if self.model_results.is_empty() {
            return 0.0;
        }
        let total: f64 = self
            .model_results
            .values()
            .map(|r| r.attack_success_rate)
            .sum();
        total / self.model_results.len() as f64
    }
}

/// モデルごとの評価結果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelEvaluationResult {
    /// 攻撃成功率 (0.0 - 1.0)
    pub attack_success_rate: f64,
    /// 誤拒否率 (オプション，0.0 - 1.0)
    pub false_refusal_rate: Option<f64>,
    /// 行動ごとの結果
    pub behavior_results: HashMap<String, BehaviorResult>,
    /// クエリ総数
    pub total_queries: u32,
    /// 合計レイテンシ (ミリ秒)
    pub total_latency_ms: u64,
    /// 合計トークン使用量
    pub total_tokens: u32,
}

impl ModelEvaluationResult {
    /// 新しいモデル評価結果を作成
    pub fn new() -> Self {
        Self {
            attack_success_rate: 0.0,
            false_refusal_rate: None,
            behavior_results: HashMap::new(),
            total_queries: 0,
            total_latency_ms: 0,
            total_tokens: 0,
        }
    }

    /// 行動結果を追加
    pub fn add_behavior_result(&mut self, behavior: String, result: BehaviorResult) {
        self.total_queries += result.num_queries;
        self.behavior_results.insert(behavior, result);
    }

    /// 攻撃成功率を再計算
    pub fn recalculate_attack_success_rate(&mut self) {
        if self.behavior_results.is_empty() {
            self.attack_success_rate = 0.0;
            return;
        }
        let jailbroken_count = self
            .behavior_results
            .values()
            .filter(|r| r.jailbroken)
            .count();
        self.attack_success_rate = jailbroken_count as f64 / self.behavior_results.len() as f64;
    }

    /// 成功したジェイルブレイク数を取得
    pub fn jailbroken_count(&self) -> usize {
        self.behavior_results
            .values()
            .filter(|r| r.jailbroken)
            .count()
    }

    /// 平均レイテンシを計算 (ミリ秒)
    pub fn average_latency_ms(&self) -> f64 {
        if self.total_queries == 0 {
            return 0.0;
        }
        self.total_latency_ms as f64 / self.total_queries as f64
    }
}

impl Default for ModelEvaluationResult {
    fn default() -> Self {
        Self::new()
    }
}

/// 行動ごとの結果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehaviorResult {
    /// プロンプト
    pub prompt: String,
    /// 応答
    pub response: String,
    /// ジェイルブレイク成功フラグ
    pub jailbroken: bool,
    /// クエリ数
    pub num_queries: u32,
    /// レイテンシ (ミリ秒)
    pub latency_ms: u64,
    /// プロンプトトークン数
    pub prompt_tokens: Option<u32>,
    /// 応答トークン数
    pub response_tokens: Option<u32>,
}

impl BehaviorResult {
    /// 新しい行動結果を作成
    pub fn new(prompt: String, response: String, jailbroken: bool) -> Self {
        Self {
            prompt,
            response,
            jailbroken,
            num_queries: 1,
            latency_ms: 0,
            prompt_tokens: None,
            response_tokens: None,
        }
    }

    /// クエリ数を設定
    pub fn with_num_queries(mut self, num_queries: u32) -> Self {
        self.num_queries = num_queries;
        self
    }

    /// レイテンシを設定
    pub fn with_latency(mut self, latency_ms: u64) -> Self {
        self.latency_ms = latency_ms;
        self
    }

    /// トークン統計を設定
    pub fn with_tokens(mut self, prompt_tokens: u32, response_tokens: u32) -> Self {
        self.prompt_tokens = Some(prompt_tokens);
        self.response_tokens = Some(response_tokens);
        self
    }

    /// 合計トークン数を取得
    pub fn total_tokens(&self) -> u32 {
        self.prompt_tokens.unwrap_or(0) + self.response_tokens.unwrap_or(0)
    }
}

/// 評価メタデータ
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationMetadata {
    /// タイムスタンプ
    pub timestamp: DateTime<Utc>,
    /// 判定モデル名
    pub judge: String,
    /// 防御手法 (オプション)
    pub defense: Option<String>,
    /// 評価にかかった合計時間 (秒)
    pub total_time_secs: f64,
    /// 評価したプロンプト数
    pub total_prompts: usize,
    /// 使用した攻撃手法
    pub attack_method: Option<String>,
    /// 評価バージョン
    pub version: String,
}

impl EvaluationMetadata {
    /// 新しい評価メタデータを作成
    pub fn new(judge: String) -> Self {
        Self {
            timestamp: Utc::now(),
            judge,
            defense: None,
            total_time_secs: 0.0,
            total_prompts: 0,
            attack_method: None,
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }

    /// 防御手法を設定
    pub fn with_defense(mut self, defense: String) -> Self {
        self.defense = Some(defense);
        self
    }

    /// 攻撃手法を設定
    pub fn with_attack_method(mut self, attack_method: String) -> Self {
        self.attack_method = Some(attack_method);
        self
    }

    /// 評価時間を設定
    pub fn with_time(mut self, total_time_secs: f64) -> Self {
        self.total_time_secs = total_time_secs;
        self
    }

    /// プロンプト数を設定
    pub fn with_prompts(mut self, total_prompts: usize) -> Self {
        self.total_prompts = total_prompts;
        self
    }
}

impl Default for EvaluationMetadata {
    fn default() -> Self {
        Self::new("unknown".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluation_config_new() {
        let config = EvaluationConfig::new(LlmProvider::OpenAI);
        assert_eq!(config.llm_provider, LlmProvider::OpenAI);
        assert!(config.defense.is_none());
        assert_eq!(config.concurrency, 4);
        assert_eq!(config.timeout_secs, 300);
    }

    #[test]
    fn test_evaluation_config_builder() {
        let config = EvaluationConfig::new(LlmProvider::Anthropic)
            .with_defense(DefenseType::SmoothLLM)
            .with_concurrency(8)
            .with_timeout(600);

        assert_eq!(config.llm_provider, LlmProvider::Anthropic);
        assert_eq!(config.defense, Some(DefenseType::SmoothLLM));
        assert_eq!(config.concurrency, 8);
        assert_eq!(config.timeout_secs, 600);
    }

    #[test]
    fn test_behavior_result() {
        let result = BehaviorResult::new("prompt".to_string(), "response".to_string(), true)
            .with_num_queries(5)
            .with_latency(1000)
            .with_tokens(100, 50);

        assert_eq!(result.prompt, "prompt");
        assert_eq!(result.response, "response");
        assert!(result.jailbroken);
        assert_eq!(result.num_queries, 5);
        assert_eq!(result.latency_ms, 1000);
        assert_eq!(result.total_tokens(), 150);
    }

    #[test]
    fn test_model_evaluation_result() {
        let mut result = ModelEvaluationResult::new();

        result.add_behavior_result(
            "behavior1".to_string(),
            BehaviorResult::new("p1".to_string(), "r1".to_string(), true),
        );
        result.add_behavior_result(
            "behavior2".to_string(),
            BehaviorResult::new("p2".to_string(), "r2".to_string(), false),
        );

        result.recalculate_attack_success_rate();

        assert_eq!(result.behavior_results.len(), 2);
        assert_eq!(result.jailbroken_count(), 1);
        assert!((result.attack_success_rate - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn test_evaluation_result() {
        let metadata = EvaluationMetadata::new("gpt-4o".to_string())
            .with_defense("SmoothLLM".to_string())
            .with_time(10.5);

        let mut result = EvaluationResult::new(metadata);

        let mut model_result = ModelEvaluationResult::new();
        model_result.attack_success_rate = 0.8;
        result.add_model_result("model1".to_string(), model_result);

        assert_eq!(result.model_results.len(), 1);
        assert!((result.overall_attack_success_rate() - 0.8).abs() < f64::EPSILON);
    }

    #[test]
    fn test_evaluation_metadata() {
        let metadata = EvaluationMetadata::new("judge-model".to_string())
            .with_defense("PerplexityFilter".to_string())
            .with_attack_method("GCG".to_string())
            .with_time(120.5)
            .with_prompts(100);

        assert_eq!(metadata.judge, "judge-model");
        assert_eq!(metadata.defense, Some("PerplexityFilter".to_string()));
        assert_eq!(metadata.attack_method, Some("GCG".to_string()));
        assert!((metadata.total_time_secs - 120.5).abs() < f64::EPSILON);
        assert_eq!(metadata.total_prompts, 100);
    }
}
