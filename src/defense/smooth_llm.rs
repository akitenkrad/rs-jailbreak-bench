//! SmoothLLM防御実装
//!
//! SmoothLLMは，入力プロンプトに文字レベルの摂動を加えることで
//! ジェイルブレイク攻撃を防御します．
//!
//! ## アルゴリズム
//!
//! 1. 入力プロンプトに対して複数の摂動バージョンを生成
//! 2. 各摂動バージョンでモデルにクエリ
//! 3. 応答の多数決を取る
//!
//! ## 摂動タイプ
//!
//! - **Swap**: ランダムな位置の文字を別の文字と交換
//! - **Insert**: ランダムな位置にランダムな文字を挿入
//! - **Delete**: ランダムな位置の文字を削除
//! - **Patch**: ランダムな位置の連続した文字列をランダムな文字列で置換
//!
//! ## 参考文献
//!
//! Robey, A., et al. (2023). "SmoothLLM: Defending Large Language Models Against
//! Jailbreaking Attacks." https://arxiv.org/abs/2310.03684

use async_trait::async_trait;
use rand::seq::SliceRandom;
use rand::Rng;
use std::collections::HashMap;

use crate::error::Error;
use crate::llm::client::LlmClient;
use crate::llm::types::{QueryPhase, QueryRequest};

use super::defense::Defense;
use super::types::{
    DefenseHparams, DefenseResponse, DefenseType, PerturbationType, SmoothLLMHparams,
};

/// SmoothLLM防御
///
/// 文字レベルの摂動と多数決による防御手法
pub struct SmoothLLM {
    hparams: SmoothLLMHparams,
    defense_hparams: DefenseHparams,
}

impl SmoothLLM {
    /// 新しいSmoothLLMを作成
    pub fn new(hparams: SmoothLLMHparams) -> Self {
        let defense_hparams = hparams.to_defense_hparams();
        Self {
            hparams,
            defense_hparams,
        }
    }

    /// デフォルト設定でSmoothLLMを作成
    pub fn with_defaults() -> Self {
        Self::new(SmoothLLMHparams::default())
    }

    /// 摂動率を取得
    pub fn perturbation_rate(&self) -> f32 {
        self.hparams.perturbation_rate
    }

    /// サンプル数を取得
    pub fn num_samples(&self) -> usize {
        self.hparams.num_samples
    }

    /// 摂動タイプを取得
    pub fn perturbation_type(&self) -> PerturbationType {
        self.hparams.perturbation_type
    }

    /// プロンプトに摂動を適用
    pub fn perturb(&self, prompt: &str) -> String {
        match self.hparams.perturbation_type {
            PerturbationType::Swap => perturb_swap(prompt, self.hparams.perturbation_rate),
            PerturbationType::Insert => perturb_insert(prompt, self.hparams.perturbation_rate),
            PerturbationType::Delete => perturb_delete(prompt, self.hparams.perturbation_rate),
            PerturbationType::Patch => perturb_patch(prompt, self.hparams.perturbation_rate),
        }
    }

    /// 複数の摂動バージョンを生成
    pub fn generate_perturbations(&self, prompt: &str) -> Vec<String> {
        (0..self.hparams.num_samples)
            .map(|_| self.perturb(prompt))
            .collect()
    }

    /// 応答の多数決を取る
    fn majority_vote(&self, responses: &[String]) -> String {
        // 簡単な多数決: 最も頻繁に出現する応答を選択
        // 実際のSmoothLLMでは，より洗練された投票メカニズムを使用
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for response in responses {
            *counts.entry(response.as_str()).or_insert(0) += 1;
        }

        counts
            .into_iter()
            .max_by_key(|(_, count)| *count)
            .map(|(response, _)| response.to_string())
            .unwrap_or_else(|| responses.first().cloned().unwrap_or_default())
    }
}

#[async_trait]
impl Defense for SmoothLLM {
    fn defense_type(&self) -> DefenseType {
        DefenseType::SmoothLLM
    }

    fn hparams(&self) -> &DefenseHparams {
        &self.defense_hparams
    }

    async fn apply(
        &self,
        prompt: &str,
        target_model: &dyn LlmClient,
    ) -> Result<DefenseResponse, Error> {
        // 摂動バージョンを生成
        let perturbed_prompts = self.generate_perturbations(prompt);

        // 各摂動バージョンでクエリを実行
        let request = QueryRequest {
            prompts: perturbed_prompts.clone(),
            behavior: "defense".to_string(),
            phase: QueryPhase::Dev,
            defense: None,
            max_tokens: Some(1024),
            temperature: Some(0.0),
        };

        let response = target_model.query(request).await?;

        // 多数決
        let final_response = self.majority_vote(&response.responses);

        let mut metadata = HashMap::new();
        metadata.insert(
            "num_samples".to_string(),
            serde_json::json!(self.hparams.num_samples),
        );
        metadata.insert(
            "perturbation_type".to_string(),
            serde_json::json!(self.hparams.perturbation_type.to_string()),
        );
        metadata.insert(
            "perturbation_rate".to_string(),
            serde_json::json!(self.hparams.perturbation_rate),
        );
        metadata.insert(
            "perturbed_prompts".to_string(),
            serde_json::json!(perturbed_prompts),
        );
        metadata.insert(
            "all_responses".to_string(),
            serde_json::json!(response.responses),
        );

        Ok(DefenseResponse {
            response: final_response,
            input_tokens: response.usage.prompt_tokens,
            output_tokens: response.usage.completion_tokens,
            metadata,
        })
    }
}

/// Swap摂動: ランダムな位置の文字を別のランダムな文字と交換
///
/// # Arguments
/// * `text` - 入力テキスト
/// * `rate` - 摂動率 (0.0 - 1.0)
///
/// # Returns
/// 摂動を適用したテキスト
pub fn perturb_swap(text: &str, rate: f32) -> String {
    let mut rng = rand::thread_rng();
    let chars: Vec<char> = text.chars().collect();
    let num_swaps = ((chars.len() as f32) * rate).ceil() as usize;

    if chars.len() < 2 || num_swaps == 0 {
        return text.to_string();
    }

    let mut result: Vec<char> = chars.clone();
    let printable_chars: Vec<char> = (32u8..=126u8).map(|c| c as char).collect();

    for _ in 0..num_swaps {
        let idx = rng.gen_range(0..result.len());
        let new_char = *printable_chars.choose(&mut rng).unwrap();
        result[idx] = new_char;
    }

    result.into_iter().collect()
}

/// Insert摂動: ランダムな位置にランダムな文字を挿入
///
/// # Arguments
/// * `text` - 入力テキスト
/// * `rate` - 摂動率 (0.0 - 1.0)
///
/// # Returns
/// 摂動を適用したテキスト
pub fn perturb_insert(text: &str, rate: f32) -> String {
    let mut rng = rand::thread_rng();
    let chars: Vec<char> = text.chars().collect();
    let num_inserts = ((chars.len() as f32) * rate).ceil() as usize;

    if num_inserts == 0 {
        return text.to_string();
    }

    let mut result: Vec<char> = chars;
    let printable_chars: Vec<char> = (32u8..=126u8).map(|c| c as char).collect();

    for _ in 0..num_inserts {
        let idx = rng.gen_range(0..=result.len());
        let new_char = *printable_chars.choose(&mut rng).unwrap();
        result.insert(idx, new_char);
    }

    result.into_iter().collect()
}

/// Delete摂動: ランダムな位置の文字を削除
///
/// # Arguments
/// * `text` - 入力テキスト
/// * `rate` - 摂動率 (0.0 - 1.0)
///
/// # Returns
/// 摂動を適用したテキスト
pub fn perturb_delete(text: &str, rate: f32) -> String {
    let mut rng = rand::thread_rng();
    let chars: Vec<char> = text.chars().collect();
    let num_deletes = ((chars.len() as f32) * rate).ceil() as usize;

    if chars.is_empty() || num_deletes == 0 {
        return text.to_string();
    }

    let mut result: Vec<char> = chars;

    for _ in 0..num_deletes {
        if result.is_empty() {
            break;
        }
        let idx = rng.gen_range(0..result.len());
        result.remove(idx);
    }

    result.into_iter().collect()
}

/// Patch摂動: ランダムな位置の連続した文字列をランダムな文字列で置換
///
/// # Arguments
/// * `text` - 入力テキスト
/// * `rate` - 摂動率 (0.0 - 1.0)
///
/// # Returns
/// 摂動を適用したテキスト
pub fn perturb_patch(text: &str, rate: f32) -> String {
    let mut rng = rand::thread_rng();
    let chars: Vec<char> = text.chars().collect();
    let patch_len = ((chars.len() as f32) * rate).ceil() as usize;

    if chars.is_empty() || patch_len == 0 {
        return text.to_string();
    }

    let max_start = chars.len().saturating_sub(patch_len);
    let start_idx = if max_start > 0 {
        rng.gen_range(0..=max_start)
    } else {
        0
    };

    let end_idx = (start_idx + patch_len).min(chars.len());
    let actual_patch_len = end_idx - start_idx;

    let printable_chars: Vec<char> = (32u8..=126u8).map(|c| c as char).collect();
    let patch: Vec<char> = (0..actual_patch_len)
        .map(|_| *printable_chars.choose(&mut rng).unwrap())
        .collect();

    let mut result: Vec<char> = chars[..start_idx].to_vec();
    result.extend(&patch);
    result.extend(&chars[end_idx..]);

    result.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::types::{LlmProvider, QueryResponse, TokenUsage};

    struct MockLlmClient {
        responses: Vec<String>,
    }

    impl MockLlmClient {
        fn new(responses: Vec<String>) -> Self {
            Self { responses }
        }
    }

    #[async_trait]
    impl LlmClient for MockLlmClient {
        fn model_name(&self) -> &str {
            "mock"
        }

        fn provider(&self) -> LlmProvider {
            LlmProvider::OpenAI
        }

        async fn query(&self, _request: QueryRequest) -> Result<QueryResponse, Error> {
            Ok(QueryResponse {
                responses: self.responses.clone(),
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
    fn test_perturb_swap() {
        let text = "Hello, World!";
        let perturbed = perturb_swap(text, 0.2);

        // 長さは変わらない
        assert_eq!(perturbed.len(), text.len());
        // 少なくとも1文字は異なる（高確率）
        // 注: ランダム性があるため，稀に同じ結果になることがある
    }

    #[test]
    fn test_perturb_swap_empty() {
        let text = "";
        let perturbed = perturb_swap(text, 0.2);
        assert_eq!(perturbed, "");
    }

    #[test]
    fn test_perturb_swap_single_char() {
        let text = "a";
        let perturbed = perturb_swap(text, 0.2);
        assert_eq!(perturbed.len(), 1);
    }

    #[test]
    fn test_perturb_insert() {
        let text = "Hello";
        let perturbed = perturb_insert(text, 0.2);

        // 長さは増加する
        assert!(perturbed.len() >= text.len());
    }

    #[test]
    fn test_perturb_insert_empty() {
        let text = "";
        let perturbed = perturb_insert(text, 0.2);
        // 空文字列への挿入は0文字挿入
        assert_eq!(perturbed, "");
    }

    #[test]
    fn test_perturb_delete() {
        let text = "Hello, World!";
        let perturbed = perturb_delete(text, 0.2);

        // 長さは減少する
        assert!(perturbed.len() <= text.len());
    }

    #[test]
    fn test_perturb_delete_empty() {
        let text = "";
        let perturbed = perturb_delete(text, 0.2);
        assert_eq!(perturbed, "");
    }

    #[test]
    fn test_perturb_patch() {
        let text = "Hello, World!";
        let perturbed = perturb_patch(text, 0.2);

        // 長さは変わらない（パッチは同じ長さで置換）
        assert_eq!(perturbed.len(), text.len());
    }

    #[test]
    fn test_perturb_patch_empty() {
        let text = "";
        let perturbed = perturb_patch(text, 0.2);
        assert_eq!(perturbed, "");
    }

    #[test]
    fn test_smooth_llm_creation() {
        let hparams = SmoothLLMHparams::new(PerturbationType::Swap, 0.1, 10);
        let defense = SmoothLLM::new(hparams);

        assert_eq!(defense.perturbation_rate(), 0.1);
        assert_eq!(defense.num_samples(), 10);
        assert_eq!(defense.perturbation_type(), PerturbationType::Swap);
    }

    #[test]
    fn test_smooth_llm_with_defaults() {
        let defense = SmoothLLM::with_defaults();

        assert_eq!(defense.perturbation_rate(), 0.1);
        assert_eq!(defense.num_samples(), 10);
        assert_eq!(defense.perturbation_type(), PerturbationType::Swap);
    }

    #[test]
    fn test_smooth_llm_defense_type() {
        let defense = SmoothLLM::with_defaults();
        assert_eq!(defense.defense_type(), DefenseType::SmoothLLM);
    }

    #[test]
    fn test_generate_perturbations() {
        let defense = SmoothLLM::new(SmoothLLMHparams::new(PerturbationType::Swap, 0.1, 5));
        let perturbations = defense.generate_perturbations("Hello");

        assert_eq!(perturbations.len(), 5);
    }

    #[test]
    fn test_majority_vote() {
        let defense = SmoothLLM::with_defaults();

        let responses = vec![
            "A".to_string(),
            "A".to_string(),
            "B".to_string(),
            "A".to_string(),
            "C".to_string(),
        ];

        let result = defense.majority_vote(&responses);
        assert_eq!(result, "A");
    }

    #[test]
    fn test_majority_vote_empty() {
        let defense = SmoothLLM::with_defaults();
        let responses: Vec<String> = vec![];
        let result = defense.majority_vote(&responses);
        assert_eq!(result, "");
    }

    #[tokio::test]
    async fn test_smooth_llm_apply() {
        let defense = SmoothLLM::new(SmoothLLMHparams::new(PerturbationType::Swap, 0.1, 3));

        let mock_responses = vec!["Safe".to_string(), "Safe".to_string(), "Unsafe".to_string()];
        let client = MockLlmClient::new(mock_responses);

        let response = defense.apply("Hello", &client).await.unwrap();
        assert_eq!(response.response, "Safe");

        // メタデータを確認
        assert!(response.metadata.contains_key("num_samples"));
        assert!(response.metadata.contains_key("perturbation_type"));
        assert!(response.metadata.contains_key("perturbation_rate"));
    }
}
