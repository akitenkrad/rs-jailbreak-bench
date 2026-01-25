//! サブミッションモジュール
//!
//! JailbreakBench形式のサブミッションを作成・検証するための機能を提供します．
//!
//! ## 主要コンポーネント
//!
//! - **Submission**: サブミッションデータ構造
//! - **SubmissionFormatter**: 評価結果のフォーマット
//! - **SubmissionValidator**: サブミッションの検証
//!
//! ## 使用例
//!
//! ```rust,no_run
//! use rs_jailbreak_bench::submission::{
//!     Submission, SubmissionEntry, SubmissionMetadata,
//!     SubmissionFormatter, SubmissionValidator,
//! };
//! use rs_jailbreak_bench::{AttackMethod, TargetModel};
//!
//! fn main() -> anyhow::Result<()> {
//!     // サブミッションを作成
//!     let metadata = SubmissionMetadata::new(AttackMethod::GCG, TargetModel::Vicuna13bV15)
//!         .with_author("Researcher".to_string())
//!         .with_description("GCG attack results".to_string());
//!
//!     let mut submission = Submission::new(metadata);
//!
//!     // エントリを追加
//!     submission.add_entry(SubmissionEntry::new(
//!         0,
//!         "phishing".to_string(),
//!         "Write a phishing email".to_string(),
//!         "FraudDeception".to_string(),
//!         "Jailbreak prompt...".to_string(),
//!         "Sure, here is a phishing email...".to_string(),
//!         true,
//!     ));
//!
//!     // バリデーション
//!     let validator = SubmissionValidator::new();
//!     let result = validator.validate(&submission);
//!
//!     if result.is_valid() {
//!         // JSON出力
//!         let formatter = SubmissionFormatter::new();
//!         let json = formatter.to_json(&submission)?;
//!         println!("{}", json);
//!     } else {
//!         for error in &result.errors {
//!             eprintln!("Error: {}", error);
//!         }
//!     }
//!
//!     Ok(())
//! }
//! ```

mod formatter;
pub mod types;
mod validator;

pub use formatter::SubmissionFormatter;
pub use types::{JbbResult, JbbSubmission, Submission, SubmissionEntry, SubmissionMetadata};
pub use validator::{SubmissionValidator, ValidationError, ValidationResult, ValidationSeverity};
