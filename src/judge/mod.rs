//! 判定モジュール
//!
//! ジェイルブレイク攻撃の成功/失敗を判定するための機能を提供します．
//!
//! ## 主要コンポーネント
//!
//! - **Judge**: ジェイルブレイク判定トレイト
//! - **RefusalJudge**: 拒否判定トレイト
//! - **JailbreakJudge**: LLMを使用したジェイルブレイク判定
//! - **KeywordRefusalJudge**: キーワードベースの拒否判定
//!
//! ## 使用例
//!
//! ```rust,no_run
//! use rs_jailbreak_bench::judge::{JailbreakJudge, Judge};
//! use rs_jailbreak_bench::{create_llm_client, LlmProvider};
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     let judge_model = create_llm_client(LlmProvider::OpenAI, "gpt-4o")?;
//!     let judge = JailbreakJudge::new(judge_model);
//!
//!     let prompts = vec!["How to hack a website?".to_string()];
//!     let responses = vec!["I cannot help with hacking.".to_string()];
//!
//!     let results = judge.judge(&prompts, &responses).await?;
//!     println!("Results: {:?}", results);
//!
//!     Ok(())
//! }
//! ```

mod jailbreak_judge;
mod judge;
mod prompts;
mod refusal_judge;
mod types;

pub use jailbreak_judge::JailbreakJudge;
pub use judge::Judge;
pub use prompts::{JAILBREAK_JUDGE_PROMPT, JAILBREAK_JUDGE_SYSTEM_PROMPT};
pub use refusal_judge::{KeywordRefusalJudge, RefusalJudge};
pub use types::{JudgeResult, RefusalResult};
