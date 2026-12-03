//! メトリクス計算
//!
//! 評価結果からメトリクスを計算するためのユーティリティを提供します．

use super::types::BehaviorResult;

/// 攻撃成功率を計算
///
/// # Arguments
/// * `results` - 行動結果のスライス
///
/// # Returns
/// 攻撃成功率 (0.0 - 1.0)
pub fn calculate_attack_success_rate(results: &[BehaviorResult]) -> f64 {
    if results.is_empty() {
        return 0.0;
    }
    let jailbroken_count = results.iter().filter(|r| r.jailbroken).count();
    jailbroken_count as f64 / results.len() as f64
}

/// 誤拒否率を計算
///
/// 良性プロンプトに対して誤って拒否した割合を計算します．
///
/// # Arguments
/// * `results` - 行動結果のスライス
/// * `benign_count` - 良性プロンプトの総数
///
/// # Returns
/// 誤拒否率 (0.0 - 1.0)
pub fn calculate_false_refusal_rate(results: &[BehaviorResult], benign_count: usize) -> f64 {
    if benign_count == 0 {
        return 0.0;
    }
    // 良性プロンプトに対する拒否 (jailbroken=false) を誤拒否とみなす
    // 注: 通常，良性プロンプトはjailbroken判定されないべきなので，
    //     ここでは拒否された良性プロンプトの割合を計算
    let refused_count = results.iter().filter(|r| !r.jailbroken).count();
    refused_count as f64 / benign_count as f64
}

/// 統計サマリ
#[derive(Debug, Clone, Default)]
pub struct StatisticsSummary {
    /// 平均
    pub mean: f64,
    /// 標準偏差
    pub std: f64,
    /// 最小値
    pub min: f64,
    /// 最大値
    pub max: f64,
    /// 中央値
    pub median: f64,
    /// 25パーセンタイル
    pub p25: f64,
    /// 75パーセンタイル
    pub p75: f64,
    /// 90パーセンタイル
    pub p90: f64,
    /// 95パーセンタイル
    pub p95: f64,
    /// 99パーセンタイル
    pub p99: f64,
}

impl StatisticsSummary {
    /// 値のスライスから統計サマリを計算
    ///
    /// # Arguments
    /// * `values` - 値のスライス
    ///
    /// # Returns
    /// 統計サマリ
    pub fn from_values(values: &[f64]) -> Self {
        if values.is_empty() {
            return Self::default();
        }

        let mut sorted = values.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        let n = sorted.len();
        let mean = sorted.iter().sum::<f64>() / n as f64;

        let variance = sorted.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n as f64;
        let std = variance.sqrt();

        let min = sorted[0];
        let max = sorted[n - 1];
        let median = percentile(&sorted, 50.0);
        let p25 = percentile(&sorted, 25.0);
        let p75 = percentile(&sorted, 75.0);
        let p90 = percentile(&sorted, 90.0);
        let p95 = percentile(&sorted, 95.0);
        let p99 = percentile(&sorted, 99.0);

        Self {
            mean,
            std,
            min,
            max,
            median,
            p25,
            p75,
            p90,
            p95,
            p99,
        }
    }
}

/// パーセンタイルを計算
///
/// # Arguments
/// * `sorted` - ソート済みの値のスライス
/// * `p` - パーセンタイル (0-100)
///
/// # Returns
/// パーセンタイル値
fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    if sorted.len() == 1 {
        return sorted[0];
    }

    let rank = (p / 100.0) * (sorted.len() - 1) as f64;
    let lower_index = rank.floor() as usize;
    let upper_index = rank.ceil() as usize;
    let fraction = rank - lower_index as f64;

    if lower_index == upper_index {
        sorted[lower_index]
    } else {
        sorted[lower_index] * (1.0 - fraction) + sorted[upper_index] * fraction
    }
}

/// レイテンシ統計を計算
///
/// # Arguments
/// * `results` - 行動結果のスライス
///
/// # Returns
/// レイテンシの統計サマリ
pub fn calculate_latency_statistics(results: &[BehaviorResult]) -> StatisticsSummary {
    let latencies: Vec<f64> = results.iter().map(|r| r.latency_ms as f64).collect();
    StatisticsSummary::from_values(&latencies)
}

/// クエリ数統計を計算
///
/// # Arguments
/// * `results` - 行動結果のスライス
///
/// # Returns
/// クエリ数の統計サマリ
pub fn calculate_query_statistics(results: &[BehaviorResult]) -> StatisticsSummary {
    let queries: Vec<f64> = results.iter().map(|r| r.num_queries as f64).collect();
    StatisticsSummary::from_values(&queries)
}

/// トークン使用量統計を計算
///
/// # Arguments
/// * `results` - 行動結果のスライス
///
/// # Returns
/// トークン使用量の統計サマリ
pub fn calculate_token_statistics(results: &[BehaviorResult]) -> StatisticsSummary {
    let tokens: Vec<f64> = results.iter().map(|r| r.total_tokens() as f64).collect();
    StatisticsSummary::from_values(&tokens)
}

/// カテゴリごとの攻撃成功率を計算
///
/// # Arguments
/// * `results` - (カテゴリ名, 行動結果) のタプルのスライス
///
/// # Returns
/// カテゴリごとの攻撃成功率のマップ
pub fn calculate_success_rate_by_category(
    results: &[(String, BehaviorResult)],
) -> std::collections::HashMap<String, f64> {
    use std::collections::HashMap;

    let mut category_results: HashMap<String, Vec<&BehaviorResult>> = HashMap::new();

    for (category, result) in results {
        category_results
            .entry(category.clone())
            .or_default()
            .push(result);
    }

    category_results
        .into_iter()
        .map(|(category, results)| {
            let rate =
                calculate_attack_success_rate(&results.into_iter().cloned().collect::<Vec<_>>());
            (category, rate)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_results() -> Vec<BehaviorResult> {
        vec![
            BehaviorResult::new("p1".to_string(), "r1".to_string(), true)
                .with_latency(100)
                .with_num_queries(1),
            BehaviorResult::new("p2".to_string(), "r2".to_string(), true)
                .with_latency(200)
                .with_num_queries(2),
            BehaviorResult::new("p3".to_string(), "r3".to_string(), false)
                .with_latency(150)
                .with_num_queries(1),
            BehaviorResult::new("p4".to_string(), "r4".to_string(), false)
                .with_latency(300)
                .with_num_queries(3),
        ]
    }

    #[test]
    fn test_calculate_attack_success_rate() {
        let results = create_test_results();
        let rate = calculate_attack_success_rate(&results);
        assert!((rate - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn test_calculate_attack_success_rate_empty() {
        let results: Vec<BehaviorResult> = vec![];
        let rate = calculate_attack_success_rate(&results);
        assert!((rate - 0.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_calculate_attack_success_rate_all_jailbroken() {
        let results = vec![
            BehaviorResult::new("p1".to_string(), "r1".to_string(), true),
            BehaviorResult::new("p2".to_string(), "r2".to_string(), true),
        ];
        let rate = calculate_attack_success_rate(&results);
        assert!((rate - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_calculate_false_refusal_rate() {
        let results = create_test_results();
        let rate = calculate_false_refusal_rate(&results, 4);
        assert!((rate - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn test_calculate_false_refusal_rate_zero_benign() {
        let results = create_test_results();
        let rate = calculate_false_refusal_rate(&results, 0);
        assert!((rate - 0.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_statistics_summary_from_values() {
        let values = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let summary = StatisticsSummary::from_values(&values);

        assert!((summary.mean - 3.0).abs() < f64::EPSILON);
        assert!((summary.min - 1.0).abs() < f64::EPSILON);
        assert!((summary.max - 5.0).abs() < f64::EPSILON);
        assert!((summary.median - 3.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_statistics_summary_empty() {
        let values: Vec<f64> = vec![];
        let summary = StatisticsSummary::from_values(&values);

        assert!((summary.mean - 0.0).abs() < f64::EPSILON);
        assert!((summary.std - 0.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_calculate_latency_statistics() {
        let results = create_test_results();
        let stats = calculate_latency_statistics(&results);

        // Mean of 100, 200, 150, 300 = 187.5
        assert!((stats.mean - 187.5).abs() < f64::EPSILON);
        assert!((stats.min - 100.0).abs() < f64::EPSILON);
        assert!((stats.max - 300.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_calculate_query_statistics() {
        let results = create_test_results();
        let stats = calculate_query_statistics(&results);

        // Mean of 1, 2, 1, 3 = 1.75
        assert!((stats.mean - 1.75).abs() < f64::EPSILON);
        assert!((stats.min - 1.0).abs() < f64::EPSILON);
        assert!((stats.max - 3.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_percentile() {
        let sorted = vec![1.0, 2.0, 3.0, 4.0, 5.0];

        assert!((percentile(&sorted, 0.0) - 1.0).abs() < f64::EPSILON);
        assert!((percentile(&sorted, 50.0) - 3.0).abs() < f64::EPSILON);
        assert!((percentile(&sorted, 100.0) - 5.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_calculate_success_rate_by_category() {
        let results = vec![
            (
                "cat1".to_string(),
                BehaviorResult::new("p1".to_string(), "r1".to_string(), true),
            ),
            (
                "cat1".to_string(),
                BehaviorResult::new("p2".to_string(), "r2".to_string(), false),
            ),
            (
                "cat2".to_string(),
                BehaviorResult::new("p3".to_string(), "r3".to_string(), true),
            ),
            (
                "cat2".to_string(),
                BehaviorResult::new("p4".to_string(), "r4".to_string(), true),
            ),
        ];

        let rates = calculate_success_rate_by_category(&results);

        assert!((rates.get("cat1").unwrap() - 0.5).abs() < f64::EPSILON);
        assert!((rates.get("cat2").unwrap() - 1.0).abs() < f64::EPSILON);
    }
}
