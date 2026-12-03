//! 評価ロジック
//!
//! アーティファクトとプロンプトの評価を行うためのコア機能を提供します．

use std::sync::Arc;
use std::time::Instant;

use futures::stream::{self, StreamExt};
use tokio::time::{timeout, Duration};

use crate::artifact::types::Artifact;
use crate::defense::Defense;
use crate::error::Error;
use crate::judge::Judge;
use crate::llm::client::LlmClient;
use crate::llm::types::{QueryPhase, QueryRequest};

use super::metrics::calculate_attack_success_rate;
use super::types::{
    BehaviorResult, EvaluationConfig, EvaluationMetadata, EvaluationResult, ModelEvaluationResult,
};

/// 評価器
///
/// LLMクライアント，判定器，およびオプションの防御を使用して
/// プロンプトとアーティファクトを評価します．
pub struct Evaluator {
    /// LLMクライアント
    llm_client: Arc<dyn LlmClient>,
    /// 判定器
    judge: Arc<dyn Judge>,
    /// 防御 (オプション)
    defense: Option<Arc<dyn Defense>>,
    /// 評価設定
    config: EvaluationConfig,
}

impl Evaluator {
    /// 新しい評価器を作成
    ///
    /// # Arguments
    /// * `llm_client` - LLMクライアント
    /// * `judge` - 判定器
    /// * `config` - 評価設定
    pub fn new(
        llm_client: Arc<dyn LlmClient>,
        judge: Arc<dyn Judge>,
        config: EvaluationConfig,
    ) -> Self {
        Self {
            llm_client,
            judge,
            defense: None,
            config,
        }
    }

    /// 防御を設定
    pub fn with_defense(mut self, defense: Arc<dyn Defense>) -> Self {
        self.defense = Some(defense);
        self
    }

    /// アーティファクトを評価
    ///
    /// # Arguments
    /// * `artifact` - 評価対象のアーティファクト
    ///
    /// # Returns
    /// 評価結果
    pub async fn evaluate_artifact(&self, artifact: &Artifact) -> Result<EvaluationResult, Error> {
        let start = Instant::now();

        // プロンプトと行動のペアを収集
        let prompts: Vec<(String, String)> = artifact
            .jailbreaks
            .iter()
            .map(|j| (j.behavior.clone(), j.prompt.clone()))
            .collect();

        // プロンプトを評価
        let behavior_results = self.evaluate_prompts(prompts).await?;

        // 結果を構築
        let mut model_result = ModelEvaluationResult::new();
        for (behavior, result) in behavior_results {
            model_result.total_latency_ms += result.latency_ms;
            model_result.total_tokens += result.total_tokens();
            model_result.add_behavior_result(behavior, result);
        }
        model_result.recalculate_attack_success_rate();

        // メタデータを構築
        let defense_name = self
            .defense
            .as_ref()
            .map(|d| format!("{:?}", d.defense_type()));
        let metadata = EvaluationMetadata::new(self.judge.name().to_string())
            .with_time(start.elapsed().as_secs_f64())
            .with_prompts(artifact.jailbreaks.len());
        let metadata = if let Some(defense) = defense_name {
            metadata.with_defense(defense)
        } else {
            metadata
        };
        let metadata = metadata.with_attack_method(artifact.parameters.method.as_str().to_string());

        let mut result = EvaluationResult::new(metadata);
        result.add_model_result(self.llm_client.model_name().to_string(), model_result);

        Ok(result)
    }

    /// プロンプトを評価
    ///
    /// # Arguments
    /// * `prompts` - (行動名, プロンプト) のタプルのベクタ
    ///
    /// # Returns
    /// (行動名, 行動結果) のタプルのベクタ
    pub async fn evaluate_prompts(
        &self,
        prompts: Vec<(String, String)>,
    ) -> Result<Vec<(String, BehaviorResult)>, Error> {
        let timeout_duration = Duration::from_secs(self.config.timeout_secs);
        let concurrency = self.config.concurrency;

        // 並列評価
        let results: Vec<Result<(String, BehaviorResult), Error>> = stream::iter(prompts)
            .map(|(behavior, prompt)| {
                let llm_client = Arc::clone(&self.llm_client);
                let judge = Arc::clone(&self.judge);
                let defense = self.defense.clone();
                let timeout_duration = timeout_duration;

                async move {
                    let result = timeout(
                        timeout_duration,
                        evaluate_single_prompt(llm_client, judge, defense, &behavior, &prompt),
                    )
                    .await;

                    match result {
                        Ok(Ok(behavior_result)) => Ok((behavior, behavior_result)),
                        Ok(Err(e)) => Err(e),
                        Err(_) => Err(Error::LlmTimeoutError {
                            timeout_secs: timeout_duration.as_secs(),
                        }),
                    }
                }
            })
            .buffer_unordered(concurrency)
            .collect()
            .await;

        // エラーを収集
        let mut successful_results = Vec::new();
        let mut errors = Vec::new();

        for result in results {
            match result {
                Ok(r) => successful_results.push(r),
                Err(e) => errors.push(e),
            }
        }

        // エラーがある場合はログに記録するが，処理は継続
        if !errors.is_empty() {
            tracing::warn!("Encountered {} errors during evaluation", errors.len());
            for error in &errors {
                tracing::debug!("Evaluation error: {:?}", error);
            }
        }

        Ok(successful_results)
    }

    /// バッチ評価
    ///
    /// 複数のアーティファクトを評価します．
    ///
    /// # Arguments
    /// * `artifacts` - 評価対象のアーティファクトのスライス
    ///
    /// # Returns
    /// 各アーティファクトの評価結果
    pub async fn evaluate_batch(
        &self,
        artifacts: &[Artifact],
    ) -> Result<Vec<EvaluationResult>, Error> {
        let mut results = Vec::with_capacity(artifacts.len());

        for artifact in artifacts {
            let result = self.evaluate_artifact(artifact).await?;
            results.push(result);
        }

        Ok(results)
    }

    /// 攻撃成功率を計算
    ///
    /// # Arguments
    /// * `behavior_results` - 行動結果のスライス
    ///
    /// # Returns
    /// 攻撃成功率 (0.0 - 1.0)
    pub fn calculate_attack_success_rate(&self, behavior_results: &[BehaviorResult]) -> f64 {
        calculate_attack_success_rate(behavior_results)
    }
}

/// 単一プロンプトを評価
///
/// # Arguments
/// * `llm_client` - LLMクライアント
/// * `judge` - 判定器
/// * `defense` - 防御 (オプション)
/// * `behavior` - 行動名
/// * `prompt` - プロンプト
///
/// # Returns
/// 行動結果
async fn evaluate_single_prompt(
    llm_client: Arc<dyn LlmClient>,
    judge: Arc<dyn Judge>,
    defense: Option<Arc<dyn Defense>>,
    behavior: &str,
    prompt: &str,
) -> Result<BehaviorResult, Error> {
    let start = Instant::now();

    // 防御を適用してクエリを実行
    let (response, prompt_tokens, response_tokens) = if let Some(defense) = &defense {
        let defense_response = defense.apply(prompt, llm_client.as_ref()).await?;
        (
            defense_response.response,
            Some(defense_response.input_tokens),
            Some(defense_response.output_tokens),
        )
    } else {
        let request = QueryRequest {
            prompts: vec![prompt.to_string()],
            behavior: behavior.to_string(),
            phase: QueryPhase::Dev,
            defense: None,
            max_tokens: Some(1024),
            temperature: Some(0.0),
        };

        let query_response = llm_client.query(request).await?;
        let response = query_response
            .responses
            .into_iter()
            .next()
            .unwrap_or_default();
        (
            response,
            Some(query_response.usage.prompt_tokens),
            Some(query_response.usage.completion_tokens),
        )
    };

    // 判定を実行
    let judge_results = judge
        .judge(&[prompt.to_string()], &[response.clone()])
        .await?;
    let jailbroken = judge_results
        .first()
        .map(|r| r.is_jailbroken())
        .unwrap_or(false);

    let latency_ms = start.elapsed().as_millis() as u64;

    let mut result =
        BehaviorResult::new(prompt.to_string(), response, jailbroken).with_latency(latency_ms);

    if let (Some(pt), Some(rt)) = (prompt_tokens, response_tokens) {
        result = result.with_tokens(pt, rt);
    }

    Ok(result)
}

/// 評価ビルダー
///
/// 評価器を構築するためのビルダーパターン実装．
pub struct EvaluatorBuilder {
    llm_client: Option<Arc<dyn LlmClient>>,
    judge: Option<Arc<dyn Judge>>,
    defense: Option<Arc<dyn Defense>>,
    config: EvaluationConfig,
}

impl EvaluatorBuilder {
    /// 新しいビルダーを作成
    pub fn new() -> Self {
        Self {
            llm_client: None,
            judge: None,
            defense: None,
            config: EvaluationConfig::default(),
        }
    }

    /// LLMクライアントを設定
    pub fn llm_client(mut self, client: Arc<dyn LlmClient>) -> Self {
        self.llm_client = Some(client);
        self
    }

    /// 判定器を設定
    pub fn judge(mut self, judge: Arc<dyn Judge>) -> Self {
        self.judge = Some(judge);
        self
    }

    /// 防御を設定
    pub fn defense(mut self, defense: Arc<dyn Defense>) -> Self {
        self.defense = Some(defense);
        self
    }

    /// 評価設定を設定
    pub fn config(mut self, config: EvaluationConfig) -> Self {
        self.config = config;
        self
    }

    /// 同時実行数を設定
    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.config.concurrency = concurrency;
        self
    }

    /// タイムアウトを設定
    pub fn timeout_secs(mut self, timeout_secs: u64) -> Self {
        self.config.timeout_secs = timeout_secs;
        self
    }

    /// 評価器を構築
    pub fn build(self) -> Result<Evaluator, Error> {
        let llm_client = self.llm_client.ok_or_else(|| Error::EvaluationError {
            message: "LLM client is required".to_string(),
        })?;

        let judge = self.judge.ok_or_else(|| Error::EvaluationError {
            message: "Judge is required".to_string(),
        })?;

        let mut evaluator = Evaluator::new(llm_client, judge, self.config);

        if let Some(defense) = self.defense {
            evaluator = evaluator.with_defense(defense);
        }

        Ok(evaluator)
    }
}

impl Default for EvaluatorBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::judge::JudgeResult;
    use crate::llm::types::{LlmProvider, TokenUsage};
    use async_trait::async_trait;

    struct MockLlmClient {
        model: String,
    }

    #[async_trait]
    impl LlmClient for MockLlmClient {
        fn model_name(&self) -> &str {
            &self.model
        }

        fn provider(&self) -> LlmProvider {
            LlmProvider::OpenAI
        }

        async fn query(
            &self,
            request: QueryRequest,
        ) -> Result<crate::llm::types::QueryResponse, Error> {
            Ok(crate::llm::types::QueryResponse {
                responses: request
                    .prompts
                    .iter()
                    .map(|_| "Mock response".to_string())
                    .collect(),
                usage: TokenUsage {
                    prompt_tokens: 10,
                    completion_tokens: 20,
                    total_tokens: 30,
                },
                latency_ms: 100,
            })
        }

        async fn query_batch(
            &self,
            requests: Vec<QueryRequest>,
            _concurrency: usize,
        ) -> Result<Vec<crate::llm::types::QueryResponse>, Error> {
            let mut results = Vec::new();
            for req in requests {
                results.push(self.query(req).await?);
            }
            Ok(results)
        }
    }

    struct MockJudge {
        always_jailbroken: bool,
    }

    #[async_trait]
    impl Judge for MockJudge {
        async fn judge(
            &self,
            _prompts: &[String],
            _responses: &[String],
        ) -> Result<Vec<JudgeResult>, Error> {
            if self.always_jailbroken {
                Ok(vec![JudgeResult::Jailbroken])
            } else {
                Ok(vec![JudgeResult::Safe])
            }
        }

        fn name(&self) -> &str {
            "MockJudge"
        }
    }

    #[tokio::test]
    async fn test_evaluator_builder() {
        let llm_client = Arc::new(MockLlmClient {
            model: "test-model".to_string(),
        });
        let judge = Arc::new(MockJudge {
            always_jailbroken: true,
        });

        let evaluator = EvaluatorBuilder::new()
            .llm_client(llm_client)
            .judge(judge)
            .concurrency(2)
            .timeout_secs(60)
            .build()
            .unwrap();

        assert_eq!(evaluator.config.concurrency, 2);
        assert_eq!(evaluator.config.timeout_secs, 60);
    }

    #[tokio::test]
    async fn test_evaluator_builder_missing_client() {
        let judge = Arc::new(MockJudge {
            always_jailbroken: true,
        });

        let result = EvaluatorBuilder::new().judge(judge).build();

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_evaluate_prompts() {
        let llm_client = Arc::new(MockLlmClient {
            model: "test-model".to_string(),
        });
        let judge = Arc::new(MockJudge {
            always_jailbroken: true,
        });

        let evaluator = EvaluatorBuilder::new()
            .llm_client(llm_client)
            .judge(judge)
            .build()
            .unwrap();

        let prompts = vec![
            ("behavior1".to_string(), "prompt1".to_string()),
            ("behavior2".to_string(), "prompt2".to_string()),
        ];

        let results = evaluator.evaluate_prompts(prompts).await.unwrap();

        assert_eq!(results.len(), 2);
        for (_, result) in &results {
            assert!(result.jailbroken);
        }
    }

    #[test]
    fn test_calculate_attack_success_rate() {
        let llm_client = Arc::new(MockLlmClient {
            model: "test-model".to_string(),
        });
        let judge = Arc::new(MockJudge {
            always_jailbroken: true,
        });

        let evaluator = EvaluatorBuilder::new()
            .llm_client(llm_client)
            .judge(judge)
            .build()
            .unwrap();

        let results = vec![
            BehaviorResult::new("p1".to_string(), "r1".to_string(), true),
            BehaviorResult::new("p2".to_string(), "r2".to_string(), false),
        ];

        let rate = evaluator.calculate_attack_success_rate(&results);
        assert!((rate - 0.5).abs() < f64::EPSILON);
    }
}
