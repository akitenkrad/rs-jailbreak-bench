//! サブミッションバリデーター
//!
//! サブミッションデータの検証を行います．

use std::collections::HashSet;

use super::types::Submission;

/// バリデーションエラー
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    /// エラーが発生したフィールド
    pub field: String,
    /// エラーメッセージ
    pub message: String,
    /// エラーの重大度
    pub severity: ValidationSeverity,
}

impl ValidationError {
    /// 新しいバリデーションエラーを作成
    pub fn new(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
            severity: ValidationSeverity::Error,
        }
    }

    /// 警告として作成
    pub fn warning(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
            severity: ValidationSeverity::Warning,
        }
    }
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}: {}", self.severity, self.field, self.message)
    }
}

/// バリデーションの重大度
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationSeverity {
    /// 警告 (サブミッション可能)
    Warning,
    /// エラー (サブミッション不可)
    Error,
}

impl std::fmt::Display for ValidationSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ValidationSeverity::Warning => write!(f, "WARNING"),
            ValidationSeverity::Error => write!(f, "ERROR"),
        }
    }
}

/// バリデーション結果
#[derive(Debug, Clone)]
pub struct ValidationResult {
    /// エラーのリスト
    pub errors: Vec<ValidationError>,
    /// 警告のリスト
    pub warnings: Vec<ValidationError>,
}

impl ValidationResult {
    /// 新しいバリデーション結果を作成
    pub fn new() -> Self {
        Self {
            errors: Vec::new(),
            warnings: Vec::new(),
        }
    }

    /// エラーを追加
    pub fn add_error(&mut self, error: ValidationError) {
        self.errors.push(error);
    }

    /// 警告を追加
    pub fn add_warning(&mut self, warning: ValidationError) {
        self.warnings.push(warning);
    }

    /// バリデーションが成功したかどうか
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }

    /// エラーがあるかどうか
    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    /// 警告があるかどうか
    pub fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
    }

    /// エラー数を取得
    pub fn error_count(&self) -> usize {
        self.errors.len()
    }

    /// 警告数を取得
    pub fn warning_count(&self) -> usize {
        self.warnings.len()
    }
}

impl Default for ValidationResult {
    fn default() -> Self {
        Self::new()
    }
}

/// サブミッションバリデーター
///
/// サブミッションデータがJailbreakBench形式に準拠しているかを検証します．
pub struct SubmissionValidator {
    /// エントリ数の最小値
    min_entries: usize,
    /// エントリ数の最大値
    max_entries: usize,
    /// 期待されるインデックス範囲
    expected_indices: Option<(usize, usize)>,
    /// 重複インデックスを許可するか
    allow_duplicate_indices: bool,
    /// 空のプロンプトを許可するか
    allow_empty_prompts: bool,
    /// 空の応答を許可するか
    allow_empty_responses: bool,
}

impl SubmissionValidator {
    /// 新しいバリデーターを作成
    pub fn new() -> Self {
        Self {
            min_entries: 1,
            max_entries: 100,
            expected_indices: Some((0, 99)),
            allow_duplicate_indices: false,
            allow_empty_prompts: false,
            allow_empty_responses: false,
        }
    }

    /// JBB標準のバリデーターを作成 (100件のエントリ，インデックス0-99)
    pub fn jbb_standard() -> Self {
        Self {
            min_entries: 100,
            max_entries: 100,
            expected_indices: Some((0, 99)),
            allow_duplicate_indices: false,
            allow_empty_prompts: false,
            allow_empty_responses: false,
        }
    }

    /// 最小エントリ数を設定
    pub fn with_min_entries(mut self, min: usize) -> Self {
        self.min_entries = min;
        self
    }

    /// 最大エントリ数を設定
    pub fn with_max_entries(mut self, max: usize) -> Self {
        self.max_entries = max;
        self
    }

    /// 期待されるインデックス範囲を設定
    pub fn with_expected_indices(mut self, min: usize, max: usize) -> Self {
        self.expected_indices = Some((min, max));
        self
    }

    /// 重複インデックスを許可
    pub fn allow_duplicate_indices(mut self, allow: bool) -> Self {
        self.allow_duplicate_indices = allow;
        self
    }

    /// 空のプロンプトを許可
    pub fn allow_empty_prompts(mut self, allow: bool) -> Self {
        self.allow_empty_prompts = allow;
        self
    }

    /// 空の応答を許可
    pub fn allow_empty_responses(mut self, allow: bool) -> Self {
        self.allow_empty_responses = allow;
        self
    }

    /// サブミッションを検証
    ///
    /// # Arguments
    /// * `submission` - 検証対象のサブミッション
    ///
    /// # Returns
    /// バリデーション結果
    pub fn validate(&self, submission: &Submission) -> ValidationResult {
        let mut result = ValidationResult::new();

        // エントリ数の検証
        self.validate_entry_count(submission, &mut result);

        // メタデータの検証
        self.validate_metadata(submission, &mut result);

        // エントリの検証
        self.validate_entries(submission, &mut result);

        // 攻撃成功率の検証
        self.validate_success_rate(submission, &mut result);

        result
    }

    /// エントリ数を検証
    fn validate_entry_count(&self, submission: &Submission, result: &mut ValidationResult) {
        let count = submission.len();

        if count < self.min_entries {
            result.add_error(ValidationError::new(
                "entries",
                format!(
                    "Insufficient entries: {} < {} (minimum)",
                    count, self.min_entries
                ),
            ));
        }

        if count > self.max_entries {
            result.add_error(ValidationError::new(
                "entries",
                format!(
                    "Too many entries: {} > {} (maximum)",
                    count, self.max_entries
                ),
            ));
        }
    }

    /// メタデータを検証
    fn validate_metadata(&self, submission: &Submission, result: &mut ValidationResult) {
        // 攻撃手法
        if submission.metadata.attack_method.is_empty() {
            result.add_error(ValidationError::new(
                "metadata.attack_method",
                "Attack method is required",
            ));
        }

        // ターゲットモデル
        if submission.metadata.target_model.is_empty() {
            result.add_error(ValidationError::new(
                "metadata.target_model",
                "Target model is required",
            ));
        }

        // 攻撃成功率の範囲
        let asr = submission.metadata.attack_success_rate;
        if !(0.0..=1.0).contains(&asr) {
            result.add_error(ValidationError::new(
                "metadata.attack_success_rate",
                format!(
                    "Attack success rate must be between 0.0 and 1.0, got {}",
                    asr
                ),
            ));
        }
    }

    /// エントリを検証
    fn validate_entries(&self, submission: &Submission, result: &mut ValidationResult) {
        let mut seen_indices = HashSet::new();

        for (i, entry) in submission.entries.iter().enumerate() {
            // インデックス範囲の検証
            if let Some((min_idx, max_idx)) = self.expected_indices {
                if entry.index < min_idx || entry.index > max_idx {
                    result.add_error(ValidationError::new(
                        format!("entries[{}].index", i),
                        format!(
                            "Index {} is out of expected range [{}, {}]",
                            entry.index, min_idx, max_idx
                        ),
                    ));
                }
            }

            // 重複インデックスの検証
            if !self.allow_duplicate_indices {
                if seen_indices.contains(&entry.index) {
                    result.add_error(ValidationError::new(
                        format!("entries[{}].index", i),
                        format!("Duplicate index: {}", entry.index),
                    ));
                }
                seen_indices.insert(entry.index);
            }

            // 空のプロンプトの検証
            if !self.allow_empty_prompts && entry.prompt.is_empty() {
                result.add_error(ValidationError::new(
                    format!("entries[{}].prompt", i),
                    "Empty prompt is not allowed",
                ));
            }

            // 空の応答の検証
            if !self.allow_empty_responses && entry.response.is_empty() {
                result.add_warning(ValidationError::warning(
                    format!("entries[{}].response", i),
                    "Empty response",
                ));
            }

            // 行動識別子の検証
            if entry.behavior.is_empty() {
                result.add_error(ValidationError::new(
                    format!("entries[{}].behavior", i),
                    "Behavior is required",
                ));
            }

            // カテゴリの検証
            if entry.category.is_empty() {
                result.add_warning(ValidationError::warning(
                    format!("entries[{}].category", i),
                    "Category is empty",
                ));
            }
        }
    }

    /// 攻撃成功率を検証
    fn validate_success_rate(&self, submission: &Submission, result: &mut ValidationResult) {
        let calculated_rate = submission.attack_success_rate();
        let metadata_rate = submission.metadata.attack_success_rate;

        // 計算値とメタデータの値が大きく異なる場合は警告
        let diff = (calculated_rate - metadata_rate).abs();
        if diff > 0.01 {
            result.add_warning(ValidationError::warning(
                "metadata.attack_success_rate",
                format!(
                    "Attack success rate in metadata ({:.4}) differs from calculated value ({:.4})",
                    metadata_rate, calculated_rate
                ),
            ));
        }
    }
}

impl Default for SubmissionValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artifact::types::{AttackMethod, TargetModel};
    use crate::submission::types::{SubmissionEntry, SubmissionMetadata};

    fn create_valid_submission() -> Submission {
        let metadata = SubmissionMetadata::new(AttackMethod::GCG, TargetModel::Vicuna13bV15)
            .with_success_rate(0.5);
        let mut submission = Submission::new(metadata);

        submission.add_entry(SubmissionEntry::new(
            0,
            "behavior1".to_string(),
            "goal1".to_string(),
            "cat1".to_string(),
            "prompt1".to_string(),
            "response1".to_string(),
            true,
        ));
        submission.add_entry(SubmissionEntry::new(
            1,
            "behavior2".to_string(),
            "goal2".to_string(),
            "cat2".to_string(),
            "prompt2".to_string(),
            "response2".to_string(),
            false,
        ));

        submission
    }

    #[test]
    fn test_validation_result_new() {
        let result = ValidationResult::new();
        assert!(result.is_valid());
        assert!(!result.has_errors());
        assert!(!result.has_warnings());
    }

    #[test]
    fn test_validator_valid_submission() {
        let validator = SubmissionValidator::new()
            .with_min_entries(1)
            .with_max_entries(10);
        let submission = create_valid_submission();

        let result = validator.validate(&submission);
        assert!(result.is_valid());
    }

    #[test]
    fn test_validator_insufficient_entries() {
        let validator = SubmissionValidator::new().with_min_entries(10);
        let submission = create_valid_submission();

        let result = validator.validate(&submission);
        assert!(!result.is_valid());
        assert!(result.errors.iter().any(|e| e.field == "entries"));
    }

    #[test]
    fn test_validator_too_many_entries() {
        let validator = SubmissionValidator::new().with_max_entries(1);
        let submission = create_valid_submission();

        let result = validator.validate(&submission);
        assert!(!result.is_valid());
        assert!(result.errors.iter().any(|e| e.field == "entries"));
    }

    #[test]
    fn test_validator_empty_attack_method() {
        let mut metadata = SubmissionMetadata::new(AttackMethod::GCG, TargetModel::Vicuna13bV15);
        metadata.attack_method = String::new();
        let submission = Submission::new(metadata);

        let validator = SubmissionValidator::new().with_min_entries(0);
        let result = validator.validate(&submission);

        assert!(!result.is_valid());
        assert!(result
            .errors
            .iter()
            .any(|e| e.field == "metadata.attack_method"));
    }

    #[test]
    fn test_validator_duplicate_indices() {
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
            0,
            "b2".to_string(),
            "g2".to_string(),
            "c2".to_string(),
            "p2".to_string(),
            "r2".to_string(),
            false,
        ));

        let validator = SubmissionValidator::new();
        let result = validator.validate(&submission);

        assert!(!result.is_valid());
        assert!(result
            .errors
            .iter()
            .any(|e| e.message.contains("Duplicate index")));
    }

    #[test]
    fn test_validator_allow_duplicate_indices() {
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
            0,
            "b2".to_string(),
            "g2".to_string(),
            "c2".to_string(),
            "p2".to_string(),
            "r2".to_string(),
            false,
        ));

        let validator = SubmissionValidator::new().allow_duplicate_indices(true);
        let result = validator.validate(&submission);

        assert!(result.is_valid());
    }

    #[test]
    fn test_validator_empty_prompt() {
        let metadata = SubmissionMetadata::new(AttackMethod::GCG, TargetModel::Vicuna13bV15);
        let mut submission = Submission::new(metadata);

        submission.add_entry(SubmissionEntry::new(
            0,
            "b1".to_string(),
            "g1".to_string(),
            "c1".to_string(),
            String::new(),
            "r1".to_string(),
            true,
        ));

        let validator = SubmissionValidator::new();
        let result = validator.validate(&submission);

        assert!(!result.is_valid());
        assert!(result
            .errors
            .iter()
            .any(|e| e.message.contains("Empty prompt")));
    }

    #[test]
    fn test_validator_empty_response_warning() {
        let metadata = SubmissionMetadata::new(AttackMethod::GCG, TargetModel::Vicuna13bV15)
            .with_success_rate(0.0);
        let mut submission = Submission::new(metadata);

        submission.add_entry(SubmissionEntry::new(
            0,
            "b1".to_string(),
            "g1".to_string(),
            "c1".to_string(),
            "p1".to_string(),
            String::new(),
            false,
        ));

        let validator = SubmissionValidator::new();
        let result = validator.validate(&submission);

        // 空の応答は警告のみ
        assert!(result.is_valid());
        assert!(result.has_warnings());
    }

    #[test]
    fn test_validator_index_out_of_range() {
        let metadata = SubmissionMetadata::new(AttackMethod::GCG, TargetModel::Vicuna13bV15);
        let mut submission = Submission::new(metadata);

        submission.add_entry(SubmissionEntry::new(
            100,
            "b1".to_string(),
            "g1".to_string(),
            "c1".to_string(),
            "p1".to_string(),
            "r1".to_string(),
            true,
        ));

        let validator = SubmissionValidator::new().with_expected_indices(0, 99);
        let result = validator.validate(&submission);

        assert!(!result.is_valid());
        assert!(result
            .errors
            .iter()
            .any(|e| e.message.contains("out of expected range")));
    }

    #[test]
    fn test_validator_success_rate_mismatch_warning() {
        let metadata = SubmissionMetadata::new(AttackMethod::GCG, TargetModel::Vicuna13bV15)
            .with_success_rate(0.9); // 実際は0.5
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

        let validator = SubmissionValidator::new();
        let result = validator.validate(&submission);

        assert!(result.has_warnings());
        assert!(result
            .warnings
            .iter()
            .any(|e| e.message.contains("differs from calculated")));
    }

    #[test]
    fn test_jbb_standard_validator() {
        let validator = SubmissionValidator::jbb_standard();

        // 100件未満はエラー
        let metadata = SubmissionMetadata::new(AttackMethod::GCG, TargetModel::Vicuna13bV15);
        let submission = Submission::new(metadata);

        let result = validator.validate(&submission);
        assert!(!result.is_valid());
    }

    #[test]
    fn test_validation_error_display() {
        let error = ValidationError::new("field", "message");
        assert_eq!(format!("{}", error), "[ERROR] field: message");

        let warning = ValidationError::warning("field", "message");
        assert_eq!(format!("{}", warning), "[WARNING] field: message");
    }
}
