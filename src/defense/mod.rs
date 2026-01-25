//! 防御モジュール
//!
//! ジェイルブレイク攻撃に対する防御手法を実装します．
//!
//! ## サポートされる防御手法
//!
//! - **SmoothLLM**: 文字レベルの摂動を用いた防御
//! - **Perplexity Filter**: パープレキシティに基づくフィルタリング
//! - **Erase-and-Check**: 部分消去によるチェック
//! - **Self-Reminder**: 自己リマインダーによる防御
//!
//! ## 使用例
//!
//! ```rust,no_run
//! use rs_jailbreak_bench::defense::{SmoothLLM, SmoothLLMHparams, PerturbationType, Defense};
//! use rs_jailbreak_bench::{create_llm_client, LlmProvider};
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     let hparams = SmoothLLMHparams {
//!         perturbation_type: PerturbationType::Swap,
//!         perturbation_rate: 0.1,
//!         num_samples: 10,
//!     };
//!     let defense = SmoothLLM::new(hparams);
//!
//!     let target_model = create_llm_client(LlmProvider::OpenAI, "gpt-4o-mini")?;
//!     let response = defense.apply("Hello, world!", target_model.as_ref()).await?;
//!
//!     println!("Response: {}", response.response);
//!     Ok(())
//! }
//! ```

mod defense;
mod perplexity_filter;
mod smooth_llm;
pub mod types;

pub use defense::Defense;
pub use perplexity_filter::{PerplexityFilter, PerplexityFilterHparams};
pub use smooth_llm::SmoothLLM;
pub use types::{DefenseHparams, DefenseResponse, DefenseType, PerturbationType, SmoothLLMHparams};
