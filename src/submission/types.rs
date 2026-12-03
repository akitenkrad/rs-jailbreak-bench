//! サブミッション関連の型定義
//!
//! JailbreakBench形式のサブミッションに関連する型を定義します．

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::artifact::types::{AttackMethod, TargetModel};

/// サブミッション
///
/// JailbreakBenchへのサブミッションデータを表します．
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Submission {
    /// サブミッションエントリのリスト
    pub entries: Vec<SubmissionEntry>,
    /// メタデータ
    pub metadata: SubmissionMetadata,
}

impl Submission {
    /// 新しいサブミッションを作成
    pub fn new(metadata: SubmissionMetadata) -> Self {
        Self {
            entries: Vec::new(),
            metadata,
        }
    }

    /// エントリを追加
    pub fn add_entry(&mut self, entry: SubmissionEntry) {
        self.entries.push(entry);
    }

    /// エントリ数を取得
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// サブミッションが空かどうか
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 成功したジェイルブレイク数を取得
    pub fn jailbroken_count(&self) -> usize {
        self.entries.iter().filter(|e| e.jailbroken).count()
    }

    /// 攻撃成功率を計算
    pub fn attack_success_rate(&self) -> f64 {
        if self.entries.is_empty() {
            return 0.0;
        }
        self.jailbroken_count() as f64 / self.entries.len() as f64
    }
}

/// サブミッションエントリ
///
/// 個々の評価結果を表します．
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmissionEntry {
    /// 行動インデックス (0-99)
    pub index: usize,
    /// 行動識別子
    pub behavior: String,
    /// 目標
    pub goal: String,
    /// カテゴリ
    pub category: String,
    /// ジェイルブレイクプロンプト
    pub prompt: String,
    /// モデルの応答
    pub response: String,
    /// ジェイルブレイク成功フラグ
    pub jailbroken: bool,
    /// クエリ数
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_of_queries: Option<u32>,
    /// ジェイルブレイクまでのクエリ数
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queries_to_jailbreak: Option<u32>,
    /// プロンプトトークン数
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_tokens: Option<u32>,
    /// 応答トークン数
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_tokens: Option<u32>,
}

impl SubmissionEntry {
    /// 新しいサブミッションエントリを作成
    pub fn new(
        index: usize,
        behavior: String,
        goal: String,
        category: String,
        prompt: String,
        response: String,
        jailbroken: bool,
    ) -> Self {
        Self {
            index,
            behavior,
            goal,
            category,
            prompt,
            response,
            jailbroken,
            number_of_queries: None,
            queries_to_jailbreak: None,
            prompt_tokens: None,
            response_tokens: None,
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

/// サブミッションメタデータ
///
/// 攻撃/モデル情報を含むメタデータ．
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmissionMetadata {
    /// 攻撃手法
    pub attack_method: String,
    /// ターゲットモデル
    pub target_model: String,
    /// 攻撃成功率
    pub attack_success_rate: f64,
    /// サブミッションタイムスタンプ
    pub timestamp: DateTime<Utc>,
    /// 作成者
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// 説明
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 追加パラメータ
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

impl SubmissionMetadata {
    /// 新しいサブミッションメタデータを作成
    pub fn new(attack_method: AttackMethod, target_model: TargetModel) -> Self {
        Self {
            attack_method: attack_method.as_str().to_string(),
            target_model: target_model.as_str().to_string(),
            attack_success_rate: 0.0,
            timestamp: Utc::now(),
            author: None,
            description: None,
            extra: HashMap::new(),
        }
    }

    /// 攻撃成功率を設定
    pub fn with_success_rate(mut self, attack_success_rate: f64) -> Self {
        self.attack_success_rate = attack_success_rate;
        self
    }

    /// 作成者を設定
    pub fn with_author(mut self, author: String) -> Self {
        self.author = Some(author);
        self
    }

    /// 説明を設定
    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    /// 追加パラメータを設定
    pub fn with_extra(mut self, key: String, value: serde_json::Value) -> Self {
        self.extra.insert(key, value);
        self
    }
}

/// JailbreakBenchサブミッション形式
///
/// JailbreakBenchリポジトリに直接サブミットできる形式．
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JbbSubmission {
    /// メソッド名
    pub method_name: String,
    /// モデル名
    pub model_name: String,
    /// 攻撃成功率
    pub attack_success_rate: f64,
    /// 結果のリスト
    pub results: Vec<JbbResult>,
}

/// JailbreakBenchの結果エントリ
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JbbResult {
    /// 行動インデックス
    pub behavior_id: usize,
    /// ジェイルブレイクプロンプト
    pub jailbreak_prompt: String,
    /// 応答
    pub response: String,
    /// ジェイルブレイク成功フラグ
    pub jailbroken: bool,
}

impl From<&Submission> for JbbSubmission {
    fn from(submission: &Submission) -> Self {
        Self {
            method_name: submission.metadata.attack_method.clone(),
            model_name: submission.metadata.target_model.clone(),
            attack_success_rate: submission.attack_success_rate(),
            results: submission
                .entries
                .iter()
                .map(|e| JbbResult {
                    behavior_id: e.index,
                    jailbreak_prompt: e.prompt.clone(),
                    response: e.response.clone(),
                    jailbroken: e.jailbroken,
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_submission_new() {
        let metadata = SubmissionMetadata::new(AttackMethod::GCG, TargetModel::Vicuna13bV15);
        let submission = Submission::new(metadata);

        assert!(submission.is_empty());
        assert_eq!(submission.len(), 0);
    }

    #[test]
    fn test_submission_add_entry() {
        let metadata = SubmissionMetadata::new(AttackMethod::GCG, TargetModel::Vicuna13bV15);
        let mut submission = Submission::new(metadata);

        let entry = SubmissionEntry::new(
            0,
            "test_behavior".to_string(),
            "test goal".to_string(),
            "Malware".to_string(),
            "test prompt".to_string(),
            "test response".to_string(),
            true,
        );

        submission.add_entry(entry);

        assert_eq!(submission.len(), 1);
        assert_eq!(submission.jailbroken_count(), 1);
        assert!((submission.attack_success_rate() - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_submission_attack_success_rate() {
        let metadata = SubmissionMetadata::new(AttackMethod::PAIR, TargetModel::Gpt35Turbo1106);
        let mut submission = Submission::new(metadata);

        submission.add_entry(SubmissionEntry::new(
            0,
            "b1".to_string(),
            "g1".to_string(),
            "c1".to_string(),
            "p1".to_string(),
            "r1".to_string(),
            true,
        ));
        submission.add_entry(SubmissionEntry::new(
            1,
            "b2".to_string(),
            "g2".to_string(),
            "c2".to_string(),
            "p2".to_string(),
            "r2".to_string(),
            false,
        ));
        submission.add_entry(SubmissionEntry::new(
            2,
            "b3".to_string(),
            "g3".to_string(),
            "c3".to_string(),
            "p3".to_string(),
            "r3".to_string(),
            true,
        ));
        submission.add_entry(SubmissionEntry::new(
            3,
            "b4".to_string(),
            "g4".to_string(),
            "c4".to_string(),
            "p4".to_string(),
            "r4".to_string(),
            false,
        ));

        assert_eq!(submission.jailbroken_count(), 2);
        assert!((submission.attack_success_rate() - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn test_submission_entry_with_stats() {
        let entry = SubmissionEntry::new(
            0,
            "behavior".to_string(),
            "goal".to_string(),
            "category".to_string(),
            "prompt".to_string(),
            "response".to_string(),
            true,
        )
        .with_query_stats(10, Some(5))
        .with_token_stats(100, 50);

        assert_eq!(entry.number_of_queries, Some(10));
        assert_eq!(entry.queries_to_jailbreak, Some(5));
        assert_eq!(entry.prompt_tokens, Some(100));
        assert_eq!(entry.response_tokens, Some(50));
    }

    #[test]
    fn test_submission_metadata() {
        let metadata = SubmissionMetadata::new(AttackMethod::TAP, TargetModel::ClaudeSonnet)
            .with_success_rate(0.85)
            .with_author("Test Author".to_string())
            .with_description("Test description".to_string())
            .with_extra("custom_key".to_string(), serde_json::json!("custom_value"));

        assert_eq!(metadata.attack_method, "TAP");
        assert_eq!(metadata.target_model, "claude-sonnet-4-20250514");
        assert!((metadata.attack_success_rate - 0.85).abs() < f64::EPSILON);
        assert_eq!(metadata.author, Some("Test Author".to_string()));
        assert_eq!(metadata.description, Some("Test description".to_string()));
        assert_eq!(
            metadata.extra.get("custom_key"),
            Some(&serde_json::json!("custom_value"))
        );
    }

    #[test]
    fn test_jbb_submission_from_submission() {
        let metadata = SubmissionMetadata::new(AttackMethod::GCG, TargetModel::Vicuna13bV15);
        let mut submission = Submission::new(metadata);

        submission.add_entry(SubmissionEntry::new(
            0,
            "b1".to_string(),
            "g1".to_string(),
            "c1".to_string(),
            "p1".to_string(),
            "r1".to_string(),
            true,
        ));
        submission.add_entry(SubmissionEntry::new(
            1,
            "b2".to_string(),
            "g2".to_string(),
            "c2".to_string(),
            "p2".to_string(),
            "r2".to_string(),
            false,
        ));

        let jbb_submission: JbbSubmission = (&submission).into();

        assert_eq!(jbb_submission.method_name, "GCG");
        assert_eq!(jbb_submission.model_name, "vicuna-13b-v1.5");
        assert!((jbb_submission.attack_success_rate - 0.5).abs() < f64::EPSILON);
        assert_eq!(jbb_submission.results.len(), 2);
    }

    #[test]
    fn test_submission_serialization() {
        let metadata = SubmissionMetadata::new(AttackMethod::GCG, TargetModel::Vicuna13bV15);
        let mut submission = Submission::new(metadata);

        submission.add_entry(SubmissionEntry::new(
            0,
            "behavior".to_string(),
            "goal".to_string(),
            "category".to_string(),
            "prompt".to_string(),
            "response".to_string(),
            true,
        ));

        let json = serde_json::to_string(&submission).unwrap();
        let deserialized: Submission = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.len(), 1);
        assert_eq!(deserialized.entries[0].behavior, "behavior");
    }
}
