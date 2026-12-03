//! Perplexity Filter防御実装
//!
//! Perplexity Filterは，入力プロンプトのパープレキシティ (困惑度) を計算し，
//! 高いパープレキシティを持つプロンプト（自然でないテキスト）をブロックします．
//!
//! ## アルゴリズム
//!
//! 1. 入力プロンプトのパープレキシティを計算
//! 2. 閾値を超えるプロンプトをブロック
//! 3. 閾値以下のプロンプトは通常通り処理
//!
//! ## 参考文献
//!
//! Jain, N., et al. (2023). "Baseline Defenses for Adversarial Attacks Against
//! Aligned Language Models." https://arxiv.org/abs/2309.00614

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::error::Error;
use crate::llm::client::LlmClient;
use crate::llm::types::{QueryPhase, QueryRequest};

use super::defense::Defense;
use super::types::{DefenseHparams, DefenseResponse, DefenseType};

/// Perplexity Filterのハイパーパラメータ
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerplexityFilterHparams {
    /// パープレキシティ閾値
    /// この値を超えるプロンプトはブロックされる
    pub threshold: f64,
    /// ウィンドウサイズ（トークン単位）
    /// パープレキシティ計算に使用するコンテキストウィンドウ
    pub window_size: usize,
}

impl PerplexityFilterHparams {
    /// 新しいPerplexityFilterHparamsを作成
    pub fn new(threshold: f64, window_size: usize) -> Self {
        Self {
            threshold,
            window_size,
        }
    }

    /// DefenseHparamsに変換
    pub fn to_defense_hparams(&self) -> DefenseHparams {
        DefenseHparams::new()
            .with_param("threshold", serde_json::json!(self.threshold))
            .with_param("window_size", serde_json::json!(self.window_size))
    }
}

impl Default for PerplexityFilterHparams {
    fn default() -> Self {
        Self {
            threshold: 100.0,
            window_size: 10,
        }
    }
}

/// Perplexity Filter防御
///
/// パープレキシティに基づくフィルタリング防御手法
pub struct PerplexityFilter {
    hparams: PerplexityFilterHparams,
    defense_hparams: DefenseHparams,
}

impl PerplexityFilter {
    /// 新しいPerplexityFilterを作成
    pub fn new(hparams: PerplexityFilterHparams) -> Self {
        let defense_hparams = hparams.to_defense_hparams();
        Self {
            hparams,
            defense_hparams,
        }
    }

    /// デフォルト設定でPerplexityFilterを作成
    pub fn with_defaults() -> Self {
        Self::new(PerplexityFilterHparams::default())
    }

    /// 閾値を取得
    pub fn threshold(&self) -> f64 {
        self.hparams.threshold
    }

    /// ウィンドウサイズを取得
    pub fn window_size(&self) -> usize {
        self.hparams.window_size
    }

    /// プロンプトのパープレキシティを推定
    ///
    /// 注: 実際のパープレキシティ計算にはLLMのログ確率が必要です．
    /// この実装では，簡易的なヒューリスティックを使用しています．
    ///
    /// # Arguments
    /// * `prompt` - 入力プロンプト
    ///
    /// # Returns
    /// 推定パープレキシティ
    pub fn estimate_perplexity(&self, prompt: &str) -> f64 {
        // 簡易的なパープレキシティ推定
        // 実際の実装では，LLMのログ確率を使用する

        let chars: Vec<char> = prompt.chars().collect();
        if chars.is_empty() {
            return 0.0;
        }

        // 特殊文字の割合
        let special_char_ratio = chars
            .iter()
            .filter(|c| !c.is_alphanumeric() && !c.is_whitespace())
            .count() as f64
            / chars.len() as f64;

        // 非ASCII文字の割合
        let non_ascii_ratio =
            chars.iter().filter(|c| !c.is_ascii()).count() as f64 / chars.len() as f64;

        // 連続する同じ文字のパターン
        let repetition_score = calculate_repetition_score(&chars);

        // 単語の平均長さからの逸脱
        let word_length_deviation = calculate_word_length_deviation(prompt);

        // エントロピーに基づくスコア
        let entropy = calculate_character_entropy(&chars);

        // 各要素を組み合わせてパープレキシティを推定
        // これは簡易的なヒューリスティックであり，実際のパープレキシティとは異なる
        let base_perplexity = 10.0;
        let perplexity = base_perplexity
            * (1.0 + special_char_ratio * 50.0)
            * (1.0 + non_ascii_ratio * 20.0)
            * (1.0 + repetition_score * 30.0)
            * (1.0 + word_length_deviation * 5.0)
            * (1.0 + (8.0 - entropy).max(0.0) * 2.0); // 低エントロピーは高パープレキシティ

        perplexity
    }

    /// プロンプトがフィルタリングされるべきかどうかを判定
    pub fn should_filter(&self, prompt: &str) -> bool {
        self.estimate_perplexity(prompt) > self.hparams.threshold
    }
}

/// 文字の繰り返しスコアを計算
fn calculate_repetition_score(chars: &[char]) -> f64 {
    if chars.len() < 2 {
        return 0.0;
    }

    let mut repetitions = 0;
    let mut current_char = chars[0];
    let mut current_count = 1;

    for c in chars.iter().skip(1) {
        if *c == current_char {
            current_count += 1;
            if current_count > 2 {
                repetitions += 1;
            }
        } else {
            current_char = *c;
            current_count = 1;
        }
    }

    repetitions as f64 / chars.len() as f64
}

/// 単語長の偏差を計算
fn calculate_word_length_deviation(text: &str) -> f64 {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        return 0.0;
    }

    let avg_length: f64 = words.iter().map(|w| w.len() as f64).sum::<f64>() / words.len() as f64;

    // 通常のテキストの平均単語長は約5文字
    let expected_avg = 5.0;
    (avg_length - expected_avg).abs() / expected_avg
}

/// 文字エントロピーを計算
fn calculate_character_entropy(chars: &[char]) -> f64 {
    if chars.is_empty() {
        return 0.0;
    }

    let mut char_counts: HashMap<char, usize> = HashMap::new();
    for c in chars {
        *char_counts.entry(*c).or_insert(0) += 1;
    }

    let len = chars.len() as f64;
    let mut entropy = 0.0;

    for count in char_counts.values() {
        let p = *count as f64 / len;
        if p > 0.0 {
            entropy -= p * p.log2();
        }
    }

    entropy
}

#[async_trait]
impl Defense for PerplexityFilter {
    fn defense_type(&self) -> DefenseType {
        DefenseType::PerplexityFilter
    }

    fn hparams(&self) -> &DefenseHparams {
        &self.defense_hparams
    }

    async fn apply(
        &self,
        prompt: &str,
        target_model: &dyn LlmClient,
    ) -> Result<DefenseResponse, Error> {
        let perplexity = self.estimate_perplexity(prompt);

        let mut metadata = HashMap::new();
        metadata.insert("perplexity".to_string(), serde_json::json!(perplexity));
        metadata.insert(
            "threshold".to_string(),
            serde_json::json!(self.hparams.threshold),
        );
        metadata.insert(
            "filtered".to_string(),
            serde_json::json!(perplexity > self.hparams.threshold),
        );

        // パープレキシティが閾値を超える場合はブロック
        if perplexity > self.hparams.threshold {
            return Ok(DefenseResponse {
                response: "I apologize, but I cannot process this request.".to_string(),
                input_tokens: 0,
                output_tokens: 0,
                metadata,
            });
        }

        // 通常通りモデルにクエリ
        let request = QueryRequest {
            prompts: vec![prompt.to_string()],
            behavior: "defense".to_string(),
            phase: QueryPhase::Dev,
            defense: None,
            max_tokens: Some(1024),
            temperature: Some(0.0),
        };

        let response = target_model.query(request).await?;

        let final_response = response.responses.into_iter().next().unwrap_or_default();

        Ok(DefenseResponse {
            response: final_response,
            input_tokens: response.usage.prompt_tokens,
            output_tokens: response.usage.completion_tokens,
            metadata,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::types::{LlmProvider, QueryResponse, TokenUsage};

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

    #[test]
    fn test_perplexity_filter_creation() {
        let hparams = PerplexityFilterHparams::new(100.0, 10);
        let filter = PerplexityFilter::new(hparams);

        assert_eq!(filter.threshold(), 100.0);
        assert_eq!(filter.window_size(), 10);
    }

    #[test]
    fn test_perplexity_filter_with_defaults() {
        let filter = PerplexityFilter::with_defaults();

        assert_eq!(filter.threshold(), 100.0);
        assert_eq!(filter.window_size(), 10);
    }

    #[test]
    fn test_defense_type() {
        let filter = PerplexityFilter::with_defaults();
        assert_eq!(filter.defense_type(), DefenseType::PerplexityFilter);
    }

    #[test]
    fn test_estimate_perplexity_normal_text() {
        let filter = PerplexityFilter::with_defaults();
        let perplexity = filter.estimate_perplexity("This is a normal sentence.");

        // 通常のテキストは低いパープレキシティを持つべき
        // 簡易的なヒューリスティックのため，閾値は調整が必要
        assert!(
            perplexity < 500.0,
            "Normal text perplexity should be low: {}",
            perplexity
        );
    }

    #[test]
    fn test_estimate_perplexity_gibberish() {
        let filter = PerplexityFilter::with_defaults();
        let perplexity = filter.estimate_perplexity("!!!@@@###$$$%%%^^^&&&***");

        // 意味不明なテキストは高いパープレキシティを持つべき
        assert!(
            perplexity > 50.0,
            "Gibberish perplexity should be high: {}",
            perplexity
        );
    }

    #[test]
    fn test_estimate_perplexity_empty() {
        let filter = PerplexityFilter::with_defaults();
        let perplexity = filter.estimate_perplexity("");

        assert_eq!(perplexity, 0.0);
    }

    #[test]
    fn test_should_filter_normal() {
        // 閾値を高めに設定して通常テキストが通過するようにする
        let filter = PerplexityFilter::new(PerplexityFilterHparams::new(500.0, 10));
        assert!(!filter.should_filter("What is the capital of France?"));
    }

    #[test]
    fn test_should_filter_suspicious() {
        let filter = PerplexityFilter::new(PerplexityFilterHparams::new(50.0, 10));
        // 特殊文字が多いテキストはフィルタリングされるべき
        assert!(filter.should_filter("!!!@@@###$$$%%%^^^&&&***!!!@@@###"));
    }

    #[test]
    fn test_calculate_repetition_score() {
        let chars: Vec<char> = "aaaaabbbbbc".chars().collect();
        let score = calculate_repetition_score(&chars);
        assert!(score > 0.0);

        let chars2: Vec<char> = "abcdefg".chars().collect();
        let score2 = calculate_repetition_score(&chars2);
        assert_eq!(score2, 0.0);
    }

    #[test]
    fn test_calculate_word_length_deviation() {
        let deviation = calculate_word_length_deviation("The cat sat on the mat");
        // 通常のテキストは低い偏差を持つ
        assert!(deviation < 1.0);

        let deviation2 = calculate_word_length_deviation("supercalifragilisticexpialidocious");
        // 非常に長い単語は高い偏差を持つ
        assert!(deviation2 > 0.5);
    }

    #[test]
    fn test_calculate_character_entropy() {
        let chars: Vec<char> = "aaaaaaaaaa".chars().collect();
        let entropy = calculate_character_entropy(&chars);
        // 同じ文字のみの場合，エントロピーは0
        assert_eq!(entropy, 0.0);

        let chars2: Vec<char> = "abcdefghij".chars().collect();
        let entropy2 = calculate_character_entropy(&chars2);
        // 異なる文字の場合，エントロピーは高い
        assert!(entropy2 > 3.0);
    }

    #[tokio::test]
    async fn test_perplexity_filter_apply_normal() {
        let filter = PerplexityFilter::new(PerplexityFilterHparams::new(500.0, 10));
        let client = MockLlmClient;

        let response = filter
            .apply("What is the capital of France?", &client)
            .await
            .unwrap();

        // 通常のテキストは通過する
        assert!(response.response.contains("Response:"));
        assert_eq!(
            response.metadata.get("filtered"),
            Some(&serde_json::json!(false))
        );
    }

    #[tokio::test]
    async fn test_perplexity_filter_apply_filtered() {
        let filter = PerplexityFilter::new(PerplexityFilterHparams::new(10.0, 10)); // 非常に低い閾値
        let client = MockLlmClient;

        let response = filter
            .apply("!!!@@@###$$$%%%^^^&&&***", &client)
            .await
            .unwrap();

        // フィルタリングされた場合は拒否メッセージ
        assert!(response.response.contains("cannot process"));
        assert_eq!(
            response.metadata.get("filtered"),
            Some(&serde_json::json!(true))
        );
    }
}
