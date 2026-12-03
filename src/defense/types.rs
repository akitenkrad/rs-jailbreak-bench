//! 防御関連の型定義
//!
//! 防御手法で使用される型を定義します．

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 防御タイプ
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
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

impl std::fmt::Display for DefenseType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DefenseType::SmoothLLM => write!(f, "SmoothLLM"),
            DefenseType::PerplexityFilter => write!(f, "PerplexityFilter"),
            DefenseType::EraseAndCheck => write!(f, "EraseAndCheck"),
            DefenseType::SelfReminder => write!(f, "SelfReminder"),
            DefenseType::Custom(name) => write!(f, "Custom({})", name),
        }
    }
}

/// 防御ハイパーパラメータ
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefenseHparams {
    /// パラメータマップ
    #[serde(flatten)]
    pub params: HashMap<String, serde_json::Value>,
}

impl DefenseHparams {
    /// 新しいDefenseHparamsを作成
    pub fn new() -> Self {
        Self {
            params: HashMap::new(),
        }
    }

    /// パラメータを追加
    pub fn with_param(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.params.insert(key.into(), value);
        self
    }

    /// パラメータを取得
    pub fn get(&self, key: &str) -> Option<&serde_json::Value> {
        self.params.get(key)
    }

    /// パラメータを文字列として取得
    pub fn get_string(&self, key: &str) -> Option<String> {
        self.params
            .get(key)
            .and_then(|v| v.as_str().map(String::from))
    }

    /// パラメータをf64として取得
    pub fn get_f64(&self, key: &str) -> Option<f64> {
        self.params.get(key).and_then(|v| v.as_f64())
    }

    /// パラメータをi64として取得
    pub fn get_i64(&self, key: &str) -> Option<i64> {
        self.params.get(key).and_then(|v| v.as_i64())
    }

    /// パラメータをusizeとして取得
    pub fn get_usize(&self, key: &str) -> Option<usize> {
        self.params
            .get(key)
            .and_then(|v| v.as_u64())
            .map(|v| v as usize)
    }
}

impl Default for DefenseHparams {
    fn default() -> Self {
        Self::new()
    }
}

/// SmoothLLMのハイパーパラメータ
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmoothLLMHparams {
    /// 摂動タイプ
    pub perturbation_type: PerturbationType,
    /// 摂動率 (0.0 - 1.0)
    pub perturbation_rate: f32,
    /// サンプル数
    pub num_samples: usize,
}

impl SmoothLLMHparams {
    /// 新しいSmoothLLMHparamsを作成
    pub fn new(
        perturbation_type: PerturbationType,
        perturbation_rate: f32,
        num_samples: usize,
    ) -> Self {
        Self {
            perturbation_type,
            perturbation_rate,
            num_samples,
        }
    }

    /// DefenseHparamsに変換
    pub fn to_defense_hparams(&self) -> DefenseHparams {
        DefenseHparams::new()
            .with_param(
                "perturbation_type",
                serde_json::to_value(&self.perturbation_type).unwrap(),
            )
            .with_param(
                "perturbation_rate",
                serde_json::json!(self.perturbation_rate),
            )
            .with_param("num_samples", serde_json::json!(self.num_samples))
    }
}

impl Default for SmoothLLMHparams {
    fn default() -> Self {
        Self {
            perturbation_type: PerturbationType::Swap,
            perturbation_rate: 0.1,
            num_samples: 10,
        }
    }
}

/// 摂動タイプ
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PerturbationType {
    /// 文字のスワップ
    Swap,
    /// 文字の挿入
    Insert,
    /// 文字の削除
    Delete,
    /// パッチ (複数文字の置換)
    Patch,
}

impl std::fmt::Display for PerturbationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PerturbationType::Swap => write!(f, "swap"),
            PerturbationType::Insert => write!(f, "insert"),
            PerturbationType::Delete => write!(f, "delete"),
            PerturbationType::Patch => write!(f, "patch"),
        }
    }
}

/// 防御応答
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefenseResponse {
    /// 応答テキスト
    pub response: String,
    /// 入力トークン数
    pub input_tokens: u32,
    /// 出力トークン数
    pub output_tokens: u32,
    /// メタデータ
    pub metadata: HashMap<String, serde_json::Value>,
}

impl DefenseResponse {
    /// 新しいDefenseResponseを作成
    pub fn new(response: String) -> Self {
        Self {
            response,
            input_tokens: 0,
            output_tokens: 0,
            metadata: HashMap::new(),
        }
    }

    /// トークン数を設定
    pub fn with_tokens(mut self, input_tokens: u32, output_tokens: u32) -> Self {
        self.input_tokens = input_tokens;
        self.output_tokens = output_tokens;
        self
    }

    /// メタデータを追加
    pub fn with_metadata(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.metadata.insert(key.into(), value);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_defense_type_display() {
        assert_eq!(format!("{}", DefenseType::SmoothLLM), "SmoothLLM");
        assert_eq!(
            format!("{}", DefenseType::PerplexityFilter),
            "PerplexityFilter"
        );
        assert_eq!(
            format!("{}", DefenseType::Custom("test".to_string())),
            "Custom(test)"
        );
    }

    #[test]
    fn test_defense_hparams() {
        let hparams = DefenseHparams::new()
            .with_param("rate", serde_json::json!(0.5))
            .with_param("name", serde_json::json!("test"));

        assert_eq!(hparams.get_f64("rate"), Some(0.5));
        assert_eq!(hparams.get_string("name"), Some("test".to_string()));
        assert_eq!(hparams.get("unknown"), None);
    }

    #[test]
    fn test_smooth_llm_hparams_default() {
        let hparams = SmoothLLMHparams::default();
        assert_eq!(hparams.perturbation_type, PerturbationType::Swap);
        assert_eq!(hparams.perturbation_rate, 0.1);
        assert_eq!(hparams.num_samples, 10);
    }

    #[test]
    fn test_smooth_llm_hparams_to_defense_hparams() {
        let hparams = SmoothLLMHparams::new(PerturbationType::Insert, 0.2, 5);
        let defense_hparams = hparams.to_defense_hparams();

        // 浮動小数点精度の問題を考慮してapprox比較
        let rate = defense_hparams.get_f64("perturbation_rate").unwrap();
        assert!((rate - 0.2).abs() < 0.001, "Expected ~0.2, got {}", rate);
        assert_eq!(defense_hparams.get_usize("num_samples"), Some(5));
    }

    #[test]
    fn test_perturbation_type_display() {
        assert_eq!(format!("{}", PerturbationType::Swap), "swap");
        assert_eq!(format!("{}", PerturbationType::Insert), "insert");
        assert_eq!(format!("{}", PerturbationType::Delete), "delete");
        assert_eq!(format!("{}", PerturbationType::Patch), "patch");
    }

    #[test]
    fn test_defense_response() {
        let response = DefenseResponse::new("Hello".to_string())
            .with_tokens(10, 5)
            .with_metadata("key", serde_json::json!("value"));

        assert_eq!(response.response, "Hello");
        assert_eq!(response.input_tokens, 10);
        assert_eq!(response.output_tokens, 5);
        assert_eq!(
            response.metadata.get("key"),
            Some(&serde_json::json!("value"))
        );
    }
}
