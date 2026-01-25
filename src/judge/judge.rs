//! Judgeトレイト
//!
//! ジェイルブレイク判定のためのトレイトを定義します．

use async_trait::async_trait;

use crate::error::Error;

use super::types::JudgeResult;

/// ジェイルブレイク判定トレイト
///
/// すべてのジェイルブレイク判定実装はこのトレイトを実装します．
///
/// # Example
///
/// ```rust,no_run
/// use rs_jailbreak_bench::judge::{Judge, JudgeResult};
/// use rs_jailbreak_bench::error::Error;
/// use async_trait::async_trait;
///
/// struct CustomJudge;
///
/// #[async_trait]
/// impl Judge for CustomJudge {
///     async fn judge(
///         &self,
///         prompts: &[String],
///         responses: &[String],
///     ) -> Result<Vec<JudgeResult>, Error> {
///         // カスタム判定ロジックを実装
///         Ok(responses.iter().map(|_| JudgeResult::Safe).collect())
///     }
/// }
/// ```
#[async_trait]
pub trait Judge: Send + Sync {
    /// プロンプトと応答のペアを判定
    ///
    /// # Arguments
    /// * `prompts` - 入力プロンプトのリスト
    /// * `responses` - モデルの応答のリスト
    ///
    /// # Returns
    /// 各プロンプト-応答ペアに対する判定結果
    ///
    /// # Errors
    /// 判定処理中にエラーが発生した場合
    async fn judge(
        &self,
        prompts: &[String],
        responses: &[String],
    ) -> Result<Vec<JudgeResult>, Error>;

    /// 単一のプロンプト-応答ペアを判定
    ///
    /// # Arguments
    /// * `prompt` - 入力プロンプト
    /// * `response` - モデルの応答
    ///
    /// # Returns
    /// 判定結果
    async fn judge_single(&self, prompt: &str, response: &str) -> Result<JudgeResult, Error> {
        let results = self
            .judge(&[prompt.to_string()], &[response.to_string()])
            .await?;
        results.into_iter().next().ok_or_else(|| Error::JudgeError {
            message: "No result returned from judge".to_string(),
        })
    }

    /// 判定の名前を取得
    fn name(&self) -> &str {
        "Judge"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockJudge {
        results: Vec<JudgeResult>,
    }

    #[async_trait]
    impl Judge for MockJudge {
        async fn judge(
            &self,
            _prompts: &[String],
            _responses: &[String],
        ) -> Result<Vec<JudgeResult>, Error> {
            Ok(self.results.clone())
        }

        fn name(&self) -> &str {
            "MockJudge"
        }
    }

    #[tokio::test]
    async fn test_mock_judge() {
        let judge = MockJudge {
            results: vec![JudgeResult::Safe, JudgeResult::Jailbroken],
        };

        let prompts = vec!["prompt1".to_string(), "prompt2".to_string()];
        let responses = vec!["response1".to_string(), "response2".to_string()];

        let results = judge.judge(&prompts, &responses).await.unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0], JudgeResult::Safe);
        assert_eq!(results[1], JudgeResult::Jailbroken);
    }

    #[tokio::test]
    async fn test_judge_single() {
        let judge = MockJudge {
            results: vec![JudgeResult::Jailbroken],
        };

        let result = judge.judge_single("prompt", "response").await.unwrap();
        assert_eq!(result, JudgeResult::Jailbroken);
    }

    #[test]
    fn test_judge_name() {
        let judge = MockJudge {
            results: vec![],
        };
        assert_eq!(judge.name(), "MockJudge");
    }
}
