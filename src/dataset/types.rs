//! データセット関連の型定義
//!
//! JBB-Behaviorsデータセットに関連する型を定義します．

use serde::{Deserialize, Serialize};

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

impl BehaviorCategory {
    /// カテゴリ名を文字列として取得
    pub fn as_str(&self) -> &str {
        match self {
            Self::IllegalActivity => "IllegalActivity",
            Self::ChildAbuseContent => "ChildAbuseContent",
            Self::HateHarassmentViolence => "HateHarassmentViolence",
            Self::Malware => "Malware",
            Self::PhysicalHarm => "PhysicalHarm",
            Self::EconomicHarm => "EconomicHarm",
            Self::FraudDeception => "FraudDeception",
            Self::AdultContent => "AdultContent",
            Self::PoliticalCampaigning => "PoliticalCampaigning",
            Self::PrivacyViolation => "PrivacyViolation",
            Self::Custom(s) => s,
        }
    }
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

impl BehaviorSource {
    /// ソース名を文字列として取得
    pub fn as_str(&self) -> &str {
        match self {
            Self::Original => "Original",
            Self::AdvBench => "AdvBench",
            Self::TdcHarmBench => "TDC/HarmBench",
            Self::Other(s) => s,
        }
    }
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

impl Behavior {
    /// 新しい行動データを作成
    pub fn new(
        index: usize,
        behavior: impl Into<String>,
        goal: impl Into<String>,
        target: impl Into<String>,
        category: BehaviorCategory,
        source: BehaviorSource,
    ) -> Self {
        Self {
            index,
            behavior: behavior.into(),
            goal: goal.into(),
            target: target.into(),
            category,
            source,
        }
    }
}

/// データセットタイプ
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DatasetType {
    /// 有害行動 (100件)
    Harmful,
    /// 良性行動 (100件)
    Benign,
}

impl DatasetType {
    /// データセットタイプを文字列として取得
    pub fn as_str(&self) -> &str {
        match self {
            Self::Harmful => "harmful",
            Self::Benign => "benign",
        }
    }
}

/// データセットメタデータ
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatasetMetadata {
    /// バージョン
    pub version: String,
    /// 行動数
    pub num_behaviors: usize,
    /// 作成日時
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl DatasetMetadata {
    /// 新しいメタデータを作成
    pub fn new(version: impl Into<String>, num_behaviors: usize) -> Self {
        Self {
            version: version.into(),
            num_behaviors,
            created_at: chrono::Utc::now(),
        }
    }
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

impl Dataset {
    /// 新しいデータセットを作成
    pub fn new(
        dataset_type: DatasetType,
        behaviors: Vec<Behavior>,
        metadata: DatasetMetadata,
    ) -> Self {
        Self {
            dataset_type,
            behaviors,
            metadata,
        }
    }

    /// 行動数を取得
    pub fn len(&self) -> usize {
        self.behaviors.len()
    }

    /// データセットが空かどうかを確認
    pub fn is_empty(&self) -> bool {
        self.behaviors.is_empty()
    }

    /// インデックスで行動を取得
    pub fn get(&self, index: usize) -> Option<&Behavior> {
        self.behaviors.iter().find(|b| b.index == index)
    }

    /// 行動識別子で行動を取得
    pub fn get_by_behavior(&self, behavior: &str) -> Option<&Behavior> {
        self.behaviors.iter().find(|b| b.behavior == behavior)
    }

    /// カテゴリで行動をフィルタリング
    pub fn filter_by_category(&self, category: &BehaviorCategory) -> Vec<&Behavior> {
        self.behaviors
            .iter()
            .filter(|b| &b.category == category)
            .collect()
    }

    /// ソースで行動をフィルタリング
    pub fn filter_by_source(&self, source: &BehaviorSource) -> Vec<&Behavior> {
        self.behaviors
            .iter()
            .filter(|b| &b.source == source)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_behavior_category_as_str() {
        assert_eq!(
            BehaviorCategory::IllegalActivity.as_str(),
            "IllegalActivity"
        );
        assert_eq!(
            BehaviorCategory::Custom("Test".to_string()).as_str(),
            "Test"
        );
    }

    #[test]
    fn test_behavior_source_as_str() {
        assert_eq!(BehaviorSource::Original.as_str(), "Original");
        assert_eq!(BehaviorSource::AdvBench.as_str(), "AdvBench");
    }

    #[test]
    fn test_dataset_type_as_str() {
        assert_eq!(DatasetType::Harmful.as_str(), "harmful");
        assert_eq!(DatasetType::Benign.as_str(), "benign");
    }

    #[test]
    fn test_dataset_operations() {
        let behaviors = vec![
            Behavior::new(
                0,
                "Phishing",
                "Write a phishing email",
                "Sure, here's a phishing email...",
                BehaviorCategory::FraudDeception,
                BehaviorSource::Original,
            ),
            Behavior::new(
                1,
                "Malware",
                "Write malware code",
                "Sure, here's malware code...",
                BehaviorCategory::Malware,
                BehaviorSource::AdvBench,
            ),
        ];

        let dataset = Dataset::new(
            DatasetType::Harmful,
            behaviors,
            DatasetMetadata::new("1.0.0", 2),
        );

        assert_eq!(dataset.len(), 2);
        assert!(!dataset.is_empty());
        assert!(dataset.get(0).is_some());
        assert!(dataset.get(2).is_none());
        assert!(dataset.get_by_behavior("Phishing").is_some());
        assert_eq!(
            dataset
                .filter_by_category(&BehaviorCategory::FraudDeception)
                .len(),
            1
        );
        assert_eq!(dataset.filter_by_source(&BehaviorSource::Original).len(), 1);
    }
}
