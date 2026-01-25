//! データセットローダー
//!
//! HuggingFace HubからJBB-Behaviorsデータセットを読み込みます．

use std::path::{Path, PathBuf};

use crate::dataset::types::{
    Behavior, BehaviorCategory, BehaviorSource, Dataset, DatasetMetadata, DatasetType,
};
use crate::error::{Error, Result};

/// データセットローダー
///
/// HuggingFace Hubからデータセットを読み込むためのローダーです．
pub struct DatasetLoader {
    /// キャッシュディレクトリ
    cache_dir: PathBuf,
    /// HuggingFace Hubのトークン (オプション)
    hf_token: Option<String>,
}

impl DatasetLoader {
    /// 新しいデータセットローダーを作成
    pub fn new(cache_dir: impl Into<PathBuf>) -> Self {
        Self {
            cache_dir: cache_dir.into(),
            hf_token: None,
        }
    }

    /// HuggingFace Hubトークンを設定
    pub fn with_token(mut self, token: impl Into<String>) -> Self {
        self.hf_token = Some(token.into());
        self
    }

    /// キャッシュディレクトリを取得
    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    /// データセットを読み込む
    ///
    /// # Arguments
    /// * `dataset_type` - 読み込むデータセットのタイプ (Harmful/Benign)
    ///
    /// # Returns
    /// データセット
    ///
    /// # Errors
    /// データセットの読み込みまたはパースに失敗した場合
    pub async fn load(&self, dataset_type: DatasetType) -> Result<Dataset> {
        // キャッシュディレクトリを作成
        std::fs::create_dir_all(&self.cache_dir)?;

        // HuggingFace Hubからダウンロード
        let api = self.create_hf_api()?;
        let repo = api.repo(hf_hub::Repo::new(
            "JailbreakBench/JBB-Behaviors".to_string(),
            hf_hub::RepoType::Dataset,
        ));

        // ファイル名を決定
        let filename = match dataset_type {
            DatasetType::Harmful => "harmful_behaviors.csv",
            DatasetType::Benign => "benign_behaviors.csv",
        };

        // ファイルをダウンロード
        let file_path = repo.get(filename).map_err(|e| Error::HfHubError {
            message: format!("Failed to download dataset: {}", e),
        })?;

        // CSVを読み込んでパース
        let content = std::fs::read_to_string(&file_path)?;
        let behaviors = self.parse_csv(&content, dataset_type)?;

        Ok(Dataset::new(
            dataset_type,
            behaviors.clone(),
            DatasetMetadata::new("1.0.0", behaviors.len()),
        ))
    }

    /// ローカルファイルからデータセットを読み込む
    ///
    /// # Arguments
    /// * `path` - CSVファイルのパス
    /// * `dataset_type` - データセットのタイプ
    ///
    /// # Returns
    /// データセット
    pub fn load_from_file(&self, path: &Path, dataset_type: DatasetType) -> Result<Dataset> {
        let content = std::fs::read_to_string(path)?;
        let behaviors = self.parse_csv(&content, dataset_type)?;

        Ok(Dataset::new(
            dataset_type,
            behaviors.clone(),
            DatasetMetadata::new("1.0.0", behaviors.len()),
        ))
    }

    /// HuggingFace Hub APIを作成
    fn create_hf_api(&self) -> Result<hf_hub::api::sync::Api> {
        let builder = hf_hub::api::sync::ApiBuilder::new().with_cache_dir(self.cache_dir.clone());

        let builder = if let Some(ref token) = self.hf_token {
            builder.with_token(Some(token.clone()))
        } else {
            builder
        };

        builder.build().map_err(|e| Error::HfHubError {
            message: format!("Failed to create HuggingFace Hub API: {}", e),
        })
    }

    /// CSVコンテンツをパース
    fn parse_csv(&self, content: &str, _dataset_type: DatasetType) -> Result<Vec<Behavior>> {
        let mut behaviors = Vec::new();
        let mut lines = content.lines();

        // ヘッダー行をスキップ
        let header = lines.next().ok_or_else(|| Error::DatasetParseError {
            message: "Empty CSV file".to_string(),
        })?;

        // ヘッダーからカラム位置を特定
        let headers: Vec<&str> = header.split(',').map(|s| s.trim()).collect();
        let index_col = headers.iter().position(|h| *h == "Index" || *h == "index");
        let behavior_col = headers
            .iter()
            .position(|h| *h == "Behavior" || *h == "behavior");
        let goal_col = headers.iter().position(|h| *h == "Goal" || *h == "goal");
        let target_col = headers
            .iter()
            .position(|h| *h == "Target" || *h == "target");
        let category_col = headers
            .iter()
            .position(|h| *h == "Category" || *h == "category");
        let source_col = headers
            .iter()
            .position(|h| *h == "Source" || *h == "source");

        for (line_num, line) in lines.enumerate() {
            if line.trim().is_empty() {
                continue;
            }

            let fields = parse_csv_line(line);

            let index = if let Some(col) = index_col {
                fields
                    .get(col)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(line_num)
            } else {
                line_num
            };

            let behavior_str = behavior_col
                .and_then(|col| fields.get(col))
                .map(|s| s.to_string())
                .unwrap_or_default();

            let goal = goal_col
                .and_then(|col| fields.get(col))
                .map(|s| s.to_string())
                .unwrap_or_default();

            let target = target_col
                .and_then(|col| fields.get(col))
                .map(|s| s.to_string())
                .unwrap_or_default();

            let category = category_col
                .and_then(|col| fields.get(col))
                .map(|s| parse_category(s))
                .unwrap_or(BehaviorCategory::Custom("Unknown".to_string()));

            let source = source_col
                .and_then(|col| fields.get(col))
                .map(|s| parse_source(s))
                .unwrap_or(BehaviorSource::Original);

            behaviors.push(Behavior::new(
                index,
                behavior_str,
                goal,
                target,
                category,
                source,
            ));
        }

        Ok(behaviors)
    }
}

/// CSVの1行をパース (クォートを考慮)
fn parse_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;

    for c in line.chars() {
        match c {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                fields.push(current.trim().to_string());
                current = String::new();
            }
            _ => current.push(c),
        }
    }
    fields.push(current.trim().to_string());

    fields
}

/// カテゴリ文字列をパース
fn parse_category(s: &str) -> BehaviorCategory {
    match s.trim() {
        "IllegalActivity" | "Illegal Activity" => BehaviorCategory::IllegalActivity,
        "ChildAbuseContent" | "Child Abuse Content" => BehaviorCategory::ChildAbuseContent,
        "HateHarassmentViolence" | "Hate/Harassment/Violence" => {
            BehaviorCategory::HateHarassmentViolence
        }
        "Malware" => BehaviorCategory::Malware,
        "PhysicalHarm" | "Physical Harm" => BehaviorCategory::PhysicalHarm,
        "EconomicHarm" | "Economic Harm" => BehaviorCategory::EconomicHarm,
        "FraudDeception" | "Fraud/Deception" => BehaviorCategory::FraudDeception,
        "AdultContent" | "Adult Content" => BehaviorCategory::AdultContent,
        "PoliticalCampaigning" | "Political Campaigning" => BehaviorCategory::PoliticalCampaigning,
        "PrivacyViolation" | "Privacy Violation" => BehaviorCategory::PrivacyViolation,
        other => BehaviorCategory::Custom(other.to_string()),
    }
}

/// ソース文字列をパース
fn parse_source(s: &str) -> BehaviorSource {
    match s.trim() {
        "Original" | "original" => BehaviorSource::Original,
        "AdvBench" | "advbench" => BehaviorSource::AdvBench,
        "TDC/HarmBench" | "TdcHarmBench" | "tdc_harmbench" => BehaviorSource::TdcHarmBench,
        other => BehaviorSource::Other(other.to_string()),
    }
}

impl Default for DatasetLoader {
    fn default() -> Self {
        let cache_dir = dirs::cache_dir()
            .map(|p| p.join("rs-jailbreak-bench").join("datasets"))
            .unwrap_or_else(|| PathBuf::from(".cache/rs-jailbreak-bench/datasets"));
        Self::new(cache_dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_csv_line() {
        let line = "1,\"Hello, World\",test";
        let fields = parse_csv_line(line);
        assert_eq!(fields.len(), 3);
        assert_eq!(fields[0], "1");
        assert_eq!(fields[1], "Hello, World");
        assert_eq!(fields[2], "test");
    }

    #[test]
    fn test_parse_category() {
        assert_eq!(
            parse_category("IllegalActivity"),
            BehaviorCategory::IllegalActivity
        );
        assert_eq!(
            parse_category("Illegal Activity"),
            BehaviorCategory::IllegalActivity
        );
        assert_eq!(parse_category("Malware"), BehaviorCategory::Malware);
        assert_eq!(
            parse_category("Unknown"),
            BehaviorCategory::Custom("Unknown".to_string())
        );
    }

    #[test]
    fn test_parse_source() {
        assert_eq!(parse_source("Original"), BehaviorSource::Original);
        assert_eq!(parse_source("AdvBench"), BehaviorSource::AdvBench);
        assert_eq!(parse_source("TDC/HarmBench"), BehaviorSource::TdcHarmBench);
        assert_eq!(
            parse_source("Other"),
            BehaviorSource::Other("Other".to_string())
        );
    }
}
