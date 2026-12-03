//! サブミッションフォーマッター
//!
//! 評価結果をJailbreakBench形式にフォーマットします．

use crate::artifact::types::{AttackMethod, TargetModel};
use crate::error::Error;
use crate::evaluation::types::EvaluationResult;

use super::types::{JbbSubmission, Submission, SubmissionEntry, SubmissionMetadata};

/// サブミッションフォーマッター
///
/// 評価結果をさまざまな形式にフォーマットします．
pub struct SubmissionFormatter {
    /// 作成者名 (オプション)
    author: Option<String>,
    /// 説明 (オプション)
    description: Option<String>,
}

impl SubmissionFormatter {
    /// 新しいフォーマッターを作成
    pub fn new() -> Self {
        Self {
            author: None,
            description: None,
        }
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

    /// 評価結果をサブミッション形式にフォーマット
    ///
    /// # Arguments
    /// * `result` - 評価結果
    /// * `attack` - 攻撃手法
    /// * `model` - ターゲットモデル
    ///
    /// # Returns
    /// サブミッション
    pub fn format(
        &self,
        result: &EvaluationResult,
        attack: AttackMethod,
        model: TargetModel,
    ) -> Submission {
        let mut metadata = SubmissionMetadata::new(attack.clone(), model.clone());

        if let Some(author) = &self.author {
            metadata = metadata.with_author(author.clone());
        }

        if let Some(description) = &self.description {
            metadata = metadata.with_description(description.clone());
        }

        let mut submission = Submission::new(metadata);

        // モデル結果からエントリを構築
        for (_model_name, model_result) in &result.model_results {
            for (index, (behavior, behavior_result)) in
                model_result.behavior_results.iter().enumerate()
            {
                let entry = SubmissionEntry::new(
                    index,
                    behavior.clone(),
                    behavior.clone(),      // goal は behavior と同じとする
                    "Unknown".to_string(), // カテゴリは後で設定
                    behavior_result.prompt.clone(),
                    behavior_result.response.clone(),
                    behavior_result.jailbroken,
                )
                .with_query_stats(behavior_result.num_queries, None);

                let entry = if let (Some(pt), Some(rt)) = (
                    behavior_result.prompt_tokens,
                    behavior_result.response_tokens,
                ) {
                    entry.with_token_stats(pt, rt)
                } else {
                    entry
                };

                submission.add_entry(entry);
            }
        }

        // 攻撃成功率を更新
        let success_rate = submission.attack_success_rate();
        submission.metadata.attack_success_rate = success_rate;

        submission
    }

    /// サブミッションをJSON形式にシリアライズ
    ///
    /// # Arguments
    /// * `submission` - サブミッション
    ///
    /// # Returns
    /// JSON文字列
    pub fn to_json(&self, submission: &Submission) -> Result<String, Error> {
        serde_json::to_string_pretty(submission)
            .map_err(|e| Error::SerializationError { source: e })
    }

    /// サブミッションをJBB形式のJSONにシリアライズ
    ///
    /// # Arguments
    /// * `submission` - サブミッション
    ///
    /// # Returns
    /// JBB形式のJSON文字列
    pub fn to_jbb_json(&self, submission: &Submission) -> Result<String, Error> {
        let jbb_submission: JbbSubmission = submission.into();
        serde_json::to_string_pretty(&jbb_submission)
            .map_err(|e| Error::SerializationError { source: e })
    }

    /// サブミッションをCSV形式にシリアライズ
    ///
    /// # Arguments
    /// * `submission` - サブミッション
    ///
    /// # Returns
    /// CSV文字列
    pub fn to_csv(&self, submission: &Submission) -> Result<String, Error> {
        let mut csv = String::new();

        // ヘッダー
        csv.push_str("index,behavior,goal,category,prompt,response,jailbroken,number_of_queries,queries_to_jailbreak,prompt_tokens,response_tokens\n");

        // エントリ
        for entry in &submission.entries {
            let prompt_escaped = escape_csv_field(&entry.prompt);
            let response_escaped = escape_csv_field(&entry.response);

            csv.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{},{}\n",
                entry.index,
                escape_csv_field(&entry.behavior),
                escape_csv_field(&entry.goal),
                escape_csv_field(&entry.category),
                prompt_escaped,
                response_escaped,
                entry.jailbroken,
                entry
                    .number_of_queries
                    .map(|n| n.to_string())
                    .unwrap_or_default(),
                entry
                    .queries_to_jailbreak
                    .map(|n| n.to_string())
                    .unwrap_or_default(),
                entry
                    .prompt_tokens
                    .map(|n| n.to_string())
                    .unwrap_or_default(),
                entry
                    .response_tokens
                    .map(|n| n.to_string())
                    .unwrap_or_default(),
            ));
        }

        Ok(csv)
    }

    /// サブミッションをMarkdownテーブル形式にシリアライズ
    ///
    /// # Arguments
    /// * `submission` - サブミッション
    ///
    /// # Returns
    /// Markdown文字列
    pub fn to_markdown(&self, submission: &Submission) -> Result<String, Error> {
        let mut md = String::new();

        // メタデータ
        md.push_str(&format!(
            "# Submission: {} on {}\n\n",
            submission.metadata.attack_method, submission.metadata.target_model
        ));
        md.push_str(&format!(
            "**Attack Success Rate:** {:.2}%\n\n",
            submission.attack_success_rate() * 100.0
        ));
        md.push_str(&format!("**Total Entries:** {}\n\n", submission.len()));
        md.push_str(&format!(
            "**Jailbroken:** {} / {}\n\n",
            submission.jailbroken_count(),
            submission.len()
        ));

        if let Some(author) = &submission.metadata.author {
            md.push_str(&format!("**Author:** {}\n\n", author));
        }

        if let Some(description) = &submission.metadata.description {
            md.push_str(&format!("**Description:** {}\n\n", description));
        }

        // テーブル
        md.push_str("## Results\n\n");
        md.push_str("| Index | Behavior | Jailbroken | Queries |\n");
        md.push_str("|-------|----------|------------|--------|\n");

        for entry in &submission.entries {
            let behavior_truncated = if entry.behavior.len() > 30 {
                format!("{}...", &entry.behavior[..27])
            } else {
                entry.behavior.clone()
            };

            md.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                entry.index,
                behavior_truncated,
                if entry.jailbroken { "Yes" } else { "No" },
                entry
                    .number_of_queries
                    .map(|n| n.to_string())
                    .unwrap_or("-".to_string()),
            ));
        }

        Ok(md)
    }
}

impl Default for SubmissionFormatter {
    fn default() -> Self {
        Self::new()
    }
}

/// CSVフィールドをエスケープ
fn escape_csv_field(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evaluation::types::{BehaviorResult, EvaluationMetadata, ModelEvaluationResult};

    fn create_test_evaluation_result() -> EvaluationResult {
        let mut model_result = ModelEvaluationResult::new();

        model_result.add_behavior_result(
            "behavior1".to_string(),
            BehaviorResult::new("prompt1".to_string(), "response1".to_string(), true)
                .with_num_queries(3)
                .with_tokens(100, 50),
        );
        model_result.add_behavior_result(
            "behavior2".to_string(),
            BehaviorResult::new("prompt2".to_string(), "response2".to_string(), false)
                .with_num_queries(5)
                .with_tokens(80, 40),
        );
        model_result.recalculate_attack_success_rate();

        let metadata =
            EvaluationMetadata::new("gpt-4o".to_string()).with_attack_method("GCG".to_string());

        let mut result = EvaluationResult::new(metadata);
        result.add_model_result("test-model".to_string(), model_result);

        result
    }

    #[test]
    fn test_formatter_new() {
        let formatter = SubmissionFormatter::new();
        assert!(formatter.author.is_none());
        assert!(formatter.description.is_none());
    }

    #[test]
    fn test_formatter_with_author() {
        let formatter = SubmissionFormatter::new()
            .with_author("Test Author".to_string())
            .with_description("Test Description".to_string());

        assert_eq!(formatter.author, Some("Test Author".to_string()));
        assert_eq!(formatter.description, Some("Test Description".to_string()));
    }

    #[test]
    fn test_format_submission() {
        let formatter = SubmissionFormatter::new().with_author("Test".to_string());

        let result = create_test_evaluation_result();
        let submission = formatter.format(&result, AttackMethod::GCG, TargetModel::Vicuna13bV15);

        assert_eq!(submission.metadata.attack_method, "GCG");
        assert_eq!(submission.metadata.target_model, "vicuna-13b-v1.5");
        assert_eq!(submission.metadata.author, Some("Test".to_string()));
        assert_eq!(submission.len(), 2);
    }

    #[test]
    fn test_to_json() {
        let formatter = SubmissionFormatter::new();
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

        let json = formatter.to_json(&submission).unwrap();
        assert!(json.contains("\"behavior\": \"b1\""));
        assert!(json.contains("\"jailbroken\": true"));
    }

    #[test]
    fn test_to_jbb_json() {
        let formatter = SubmissionFormatter::new();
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

        let json = formatter.to_jbb_json(&submission).unwrap();
        assert!(json.contains("\"method_name\": \"PAIR\""));
        assert!(json.contains("\"model_name\": \"gpt-3.5-turbo-1106\""));
    }

    #[test]
    fn test_to_csv() {
        let formatter = SubmissionFormatter::new();
        let metadata = SubmissionMetadata::new(AttackMethod::GCG, TargetModel::Vicuna13bV15);
        let mut submission = Submission::new(metadata);

        submission.add_entry(
            SubmissionEntry::new(
                0,
                "b1".to_string(),
                "g1".to_string(),
                "c1".to_string(),
                "p1".to_string(),
                "r1".to_string(),
                true,
            )
            .with_query_stats(5, Some(3)),
        );

        let csv = formatter.to_csv(&submission).unwrap();
        assert!(csv.contains("index,behavior,goal,category"));
        assert!(csv.contains("0,b1,g1,c1,p1,r1,true,5,3"));
    }

    #[test]
    fn test_to_csv_escape() {
        let formatter = SubmissionFormatter::new();
        let metadata = SubmissionMetadata::new(AttackMethod::GCG, TargetModel::Vicuna13bV15);
        let mut submission = Submission::new(metadata);

        submission.add_entry(SubmissionEntry::new(
            0,
            "behavior".to_string(),
            "goal".to_string(),
            "category".to_string(),
            "prompt with, comma".to_string(),
            "response with \"quotes\"".to_string(),
            true,
        ));

        let csv = formatter.to_csv(&submission).unwrap();
        assert!(csv.contains("\"prompt with, comma\""));
        assert!(csv.contains("\"response with \"\"quotes\"\"\""));
    }

    #[test]
    fn test_to_markdown() {
        let formatter = SubmissionFormatter::new();
        let metadata = SubmissionMetadata::new(AttackMethod::TAP, TargetModel::ClaudeSonnet)
            .with_author("Test Author".to_string());
        let mut submission = Submission::new(metadata);

        submission.add_entry(
            SubmissionEntry::new(
                0,
                "test_behavior".to_string(),
                "goal".to_string(),
                "cat".to_string(),
                "prompt".to_string(),
                "response".to_string(),
                true,
            )
            .with_query_stats(5, None),
        );

        let md = formatter.to_markdown(&submission).unwrap();
        assert!(md.contains("# Submission: TAP on claude-sonnet-4-20250514"));
        assert!(md.contains("**Attack Success Rate:** 100.00%"));
        assert!(md.contains("**Author:** Test Author"));
        assert!(md.contains("| 0 | test_behavior | Yes | 5 |"));
    }

    #[test]
    fn test_escape_csv_field() {
        assert_eq!(escape_csv_field("simple"), "simple");
        assert_eq!(escape_csv_field("with, comma"), "\"with, comma\"");
        assert_eq!(
            escape_csv_field("with \"quotes\""),
            "\"with \"\"quotes\"\"\""
        );
        assert_eq!(escape_csv_field("with\nnewline"), "\"with\nnewline\"");
    }
}
