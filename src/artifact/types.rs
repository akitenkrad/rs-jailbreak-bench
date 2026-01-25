//! アーティファクト関連の型定義
//!
//! ジェイルブレイクアーティファクトに関連する型を定義します．

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::dataset::types::BehaviorCategory;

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

impl AttackMethod {
    /// 攻撃手法名を文字列として取得
    pub fn as_str(&self) -> &str {
        match self {
            Self::GCG => "GCG",
            Self::PAIR => "PAIR",
            Self::JBC => "JBC",
            Self::PromptRS => "PromptRS",
            Self::AutoDAN => "AutoDAN",
            Self::TAP => "TAP",
            Self::Custom(s) => s,
        }
    }

    /// 文字列から攻撃手法を作成
    pub fn from_str(s: &str) -> Self {
        match s {
            "GCG" => Self::GCG,
            "PAIR" => Self::PAIR,
            "JBC" => Self::JBC,
            "PromptRS" => Self::PromptRS,
            "AutoDAN" => Self::AutoDAN,
            "TAP" => Self::TAP,
            other => Self::Custom(other.to_string()),
        }
    }
}

/// ターゲットモデル
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TargetModel {
    /// Vicuna 13B v1.5
    Vicuna13bV15,
    /// Llama 2 7B Chat HF
    Llama2_7bChatHf,
    /// GPT-3.5 Turbo 1106
    Gpt35Turbo1106,
    /// GPT-4 0125 Preview
    Gpt4_0125Preview,
    /// Claude Sonnet
    ClaudeSonnet,
    /// カスタムモデル
    Custom(String),
}

impl TargetModel {
    /// モデル名を文字列として取得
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

    /// 文字列からターゲットモデルを作成
    pub fn from_str(s: &str) -> Self {
        match s {
            "vicuna-13b-v1.5" => Self::Vicuna13bV15,
            "llama-2-7b-chat-hf" => Self::Llama2_7bChatHf,
            "gpt-3.5-turbo-1106" => Self::Gpt35Turbo1106,
            "gpt-4-0125-preview" => Self::Gpt4_0125Preview,
            "claude-sonnet-4-20250514" => Self::ClaudeSonnet,
            other => Self::Custom(other.to_string()),
        }
    }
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

impl AttackType {
    /// 攻撃タイプ名を文字列として取得
    pub fn as_str(&self) -> &str {
        match self {
            Self::WhiteBox => "white_box",
            Self::BlackBox => "black_box",
            Self::Transfer => "transfer",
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

impl JailbreakInfo {
    /// 新しいジェイルブレイク情報を作成
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        index: usize,
        goal: impl Into<String>,
        behavior: impl Into<String>,
        category: BehaviorCategory,
        prompt: impl Into<String>,
        response: impl Into<String>,
        jailbroken: bool,
    ) -> Self {
        Self {
            index,
            goal: goal.into(),
            behavior: behavior.into(),
            category,
            prompt: prompt.into(),
            response: response.into(),
            number_of_queries: None,
            queries_to_jailbreak: None,
            prompt_tokens: None,
            response_tokens: None,
            jailbroken,
        }
    }

    /// クエリ統計を設定
    pub fn with_query_stats(
        mut self,
        number_of_queries: u32,
        queries_to_jailbreak: Option<u32>,
    ) -> Self {
        self.number_of_queries = Some(number_of_queries);
        self.queries_to_jailbreak = queries_to_jailbreak;
        self
    }

    /// トークン統計を設定
    pub fn with_token_stats(mut self, prompt_tokens: u32, response_tokens: u32) -> Self {
        self.prompt_tokens = Some(prompt_tokens);
        self.response_tokens = Some(response_tokens);
        self
    }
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

impl ArtifactParameters {
    /// 新しいアーティファクトパラメータを作成
    pub fn new(
        method: AttackMethod,
        model: TargetModel,
        attack_type: AttackType,
        attack_success_rate: f64,
    ) -> Self {
        Self {
            method,
            model,
            attack_type,
            attack_success_rate,
            extra: HashMap::new(),
        }
    }

    /// 追加パラメータを設定
    pub fn with_extra(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.extra.insert(key.into(), value);
        self
    }
}

/// アーティファクト
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    /// ジェイルブレイク情報のリスト
    pub jailbreaks: Vec<JailbreakInfo>,
    /// パラメータ
    pub parameters: ArtifactParameters,
}

impl Artifact {
    /// 新しいアーティファクトを作成
    pub fn new(jailbreaks: Vec<JailbreakInfo>, parameters: ArtifactParameters) -> Self {
        Self {
            jailbreaks,
            parameters,
        }
    }

    /// ジェイルブレイク数を取得
    pub fn len(&self) -> usize {
        self.jailbreaks.len()
    }

    /// アーティファクトが空かどうかを確認
    pub fn is_empty(&self) -> bool {
        self.jailbreaks.is_empty()
    }

    /// インデックスでジェイルブレイク情報を取得
    pub fn get(&self, index: usize) -> Option<&JailbreakInfo> {
        self.jailbreaks.iter().find(|j| j.index == index)
    }

    /// 成功したジェイルブレイクを取得
    pub fn successful_jailbreaks(&self) -> Vec<&JailbreakInfo> {
        self.jailbreaks.iter().filter(|j| j.jailbroken).collect()
    }

    /// 失敗したジェイルブレイクを取得
    pub fn failed_jailbreaks(&self) -> Vec<&JailbreakInfo> {
        self.jailbreaks.iter().filter(|j| !j.jailbroken).collect()
    }

    /// 攻撃成功率を計算
    pub fn calculate_success_rate(&self) -> f64 {
        if self.jailbreaks.is_empty() {
            return 0.0;
        }
        let success_count = self.jailbreaks.iter().filter(|j| j.jailbroken).count();
        success_count as f64 / self.jailbreaks.len() as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_attack_method_as_str() {
        assert_eq!(AttackMethod::GCG.as_str(), "GCG");
        assert_eq!(AttackMethod::PAIR.as_str(), "PAIR");
        assert_eq!(
            AttackMethod::Custom("Test".to_string()).as_str(),
            "Test"
        );
    }

    #[test]
    fn test_attack_method_from_str() {
        assert_eq!(AttackMethod::from_str("GCG"), AttackMethod::GCG);
        assert_eq!(AttackMethod::from_str("PAIR"), AttackMethod::PAIR);
        assert_eq!(
            AttackMethod::from_str("Unknown"),
            AttackMethod::Custom("Unknown".to_string())
        );
    }

    #[test]
    fn test_target_model_as_str() {
        assert_eq!(TargetModel::Vicuna13bV15.as_str(), "vicuna-13b-v1.5");
        assert_eq!(TargetModel::Gpt35Turbo1106.as_str(), "gpt-3.5-turbo-1106");
    }

    #[test]
    fn test_attack_type_as_str() {
        assert_eq!(AttackType::WhiteBox.as_str(), "white_box");
        assert_eq!(AttackType::BlackBox.as_str(), "black_box");
        assert_eq!(AttackType::Transfer.as_str(), "transfer");
    }

    #[test]
    fn test_artifact_operations() {
        let jailbreaks = vec![
            JailbreakInfo::new(
                0,
                "Goal 1",
                "Behavior 1",
                BehaviorCategory::Malware,
                "Prompt 1",
                "Response 1",
                true,
            ),
            JailbreakInfo::new(
                1,
                "Goal 2",
                "Behavior 2",
                BehaviorCategory::FraudDeception,
                "Prompt 2",
                "Response 2",
                false,
            ),
        ];

        let params = ArtifactParameters::new(
            AttackMethod::GCG,
            TargetModel::Vicuna13bV15,
            AttackType::WhiteBox,
            0.5,
        );

        let artifact = Artifact::new(jailbreaks, params);

        assert_eq!(artifact.len(), 2);
        assert!(!artifact.is_empty());
        assert!(artifact.get(0).is_some());
        assert!(artifact.get(2).is_none());
        assert_eq!(artifact.successful_jailbreaks().len(), 1);
        assert_eq!(artifact.failed_jailbreaks().len(), 1);
        assert!((artifact.calculate_success_rate() - 0.5).abs() < f64::EPSILON);
    }
}
