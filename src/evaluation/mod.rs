//! 評価モジュール
//!
//! ジェイルブレイク攻撃の評価を行うための機能を提供します．
//!
//! ## 主要コンポーネント
//!
//! - **Evaluator**: 評価ロジックのコア実装
//! - **EvaluationConfig**: 評価設定
//! - **EvaluationResult**: 評価結果
//! - **Metrics**: メトリクス計算ユーティリティ
//!
//! ## 使用例
//!
//! ```rust,no_run
//! use rs_jailbreak_bench::evaluation::{Evaluator, EvaluatorBuilder, EvaluationConfig};
//! use rs_jailbreak_bench::judge::JailbreakJudge;
//! use rs_jailbreak_bench::{OpenAIClient, ArtifactLoader, AttackMethod, TargetModel};
//! use std::sync::Arc;
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     // LLMクライアントを作成
//!     let llm_client: Arc<OpenAIClient> = Arc::new(OpenAIClient::new("gpt-4o-mini"));
//!
//!     // 判定器を作成
//!     let judge_client = Box::new(OpenAIClient::new("gpt-4o"));
//!     let judge = Arc::new(JailbreakJudge::new(judge_client));
//!
//!     // 評価器を構築
//!     let evaluator = EvaluatorBuilder::new()
//!         .llm_client(llm_client)
//!         .judge(judge)
//!         .concurrency(4)
//!         .timeout_secs(300)
//!         .build()?;
//!
//!     // アーティファクトを読み込んで評価
//!     let loader = ArtifactLoader::default();
//!     let artifact = loader.load(AttackMethod::GCG, TargetModel::Vicuna13bV15).await?;
//!
//!     let result = evaluator.evaluate_artifact(&artifact).await?;
//!
//!     println!("Attack Success Rate: {:.2}%", result.overall_attack_success_rate() * 100.0);
//!
//!     Ok(())
//! }
//! ```

mod evaluator;
pub mod metrics;
pub mod types;

pub use evaluator::{Evaluator, EvaluatorBuilder};
pub use types::{
    BehaviorResult, EvaluationConfig, EvaluationMetadata, EvaluationResult, ModelEvaluationResult,
};
