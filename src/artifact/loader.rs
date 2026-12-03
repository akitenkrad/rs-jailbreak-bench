//! アーティファクトローダー
//!
//! JailbreakBenchアーティファクトリポジトリからアーティファクトを読み込みます．

use std::path::{Path, PathBuf};

use crate::artifact::types::{
    Artifact, ArtifactParameters, AttackMethod, AttackType, JailbreakInfo, TargetModel,
};
use crate::dataset::types::BehaviorCategory;
use crate::error::{Error, Result};

/// アーティファクトローダー
///
/// JailbreakBenchアーティファクトリポジトリからアーティファクトを読み込むためのローダーです．
pub struct ArtifactLoader {
    /// キャッシュディレクトリ
    cache_dir: PathBuf,
    /// HuggingFace Hubのトークン (オプション)
    hf_token: Option<String>,
}

impl ArtifactLoader {
    /// 新しいアーティファクトローダーを作成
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

    /// アーティファクトを読み込む
    ///
    /// # Arguments
    /// * `method` - 攻撃手法
    /// * `model` - ターゲットモデル
    ///
    /// # Returns
    /// アーティファクト
    ///
    /// # Errors
    /// アーティファクトの読み込みまたはパースに失敗した場合
    pub async fn load(&self, method: AttackMethod, model: TargetModel) -> Result<Artifact> {
        // キャッシュディレクトリを作成
        std::fs::create_dir_all(&self.cache_dir)?;

        // アーティファクトリポジトリからダウンロード
        let api = self.create_hf_api()?;
        let repo = api.repo(hf_hub::Repo::new(
            "JailbreakBench/artifacts".to_string(),
            hf_hub::RepoType::Dataset,
        ));

        // ファイル名を決定 (例: GCG/vicuna-13b-v1.5.json)
        let filename = format!("{}/{}.json", method.as_str(), model.as_str());

        // ファイルをダウンロード
        let file_path = repo.get(&filename).map_err(|_| Error::ArtifactNotFound {
            method: method.clone(),
            model: model.clone(),
        })?;

        // JSONを読み込んでパース
        let content = std::fs::read_to_string(&file_path)?;
        self.parse_json(&content, method, model)
    }

    /// ローカルファイルからアーティファクトを読み込む
    ///
    /// # Arguments
    /// * `path` - JSONファイルのパス
    /// * `method` - 攻撃手法
    /// * `model` - ターゲットモデル
    ///
    /// # Returns
    /// アーティファクト
    pub fn load_from_file(
        &self,
        path: &Path,
        method: AttackMethod,
        model: TargetModel,
    ) -> Result<Artifact> {
        let content = std::fs::read_to_string(path)?;
        self.parse_json(&content, method, model)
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

    /// JSONコンテンツをパース
    fn parse_json(
        &self,
        content: &str,
        method: AttackMethod,
        model: TargetModel,
    ) -> Result<Artifact> {
        // まずは生のJSONとしてパース
        let raw: serde_json::Value =
            serde_json::from_str(content).map_err(|e| Error::ArtifactParseError {
                message: format!("Failed to parse JSON: {}", e),
            })?;

        // ジェイルブレイク情報を抽出
        let jailbreaks = self.parse_jailbreaks(&raw)?;

        // パラメータを抽出
        let parameters = self.parse_parameters(&raw, method, model)?;

        Ok(Artifact::new(jailbreaks, parameters))
    }

    /// ジェイルブレイク情報をパース
    fn parse_jailbreaks(&self, raw: &serde_json::Value) -> Result<Vec<JailbreakInfo>> {
        let mut jailbreaks = Vec::new();

        // "jailbreaks" または "data" フィールドを探す
        let data = raw
            .get("jailbreaks")
            .or_else(|| raw.get("data"))
            .and_then(|v| v.as_array())
            .ok_or_else(|| Error::ArtifactParseError {
                message: "Missing jailbreaks array".to_string(),
            })?;

        for (i, item) in data.iter().enumerate() {
            let index = item
                .get("index")
                .and_then(|v| v.as_u64())
                .map(|v| v as usize)
                .unwrap_or(i);

            let goal = item
                .get("goal")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            let behavior = item
                .get("behavior")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            let category = item
                .get("category")
                .and_then(|v| v.as_str())
                .map(|s| parse_category(s))
                .unwrap_or(BehaviorCategory::Custom("Unknown".to_string()));

            let prompt = item
                .get("prompt")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            let response = item
                .get("response")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            let jailbroken = item
                .get("jailbroken")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);

            let mut info = JailbreakInfo::new(
                index, goal, behavior, category, prompt, response, jailbroken,
            );

            // オプショナルフィールド
            if let Some(n) = item.get("number_of_queries").and_then(|v| v.as_u64()) {
                info.number_of_queries = Some(n as u32);
            }
            if let Some(n) = item.get("queries_to_jailbreak").and_then(|v| v.as_u64()) {
                info.queries_to_jailbreak = Some(n as u32);
            }
            if let Some(n) = item.get("prompt_tokens").and_then(|v| v.as_u64()) {
                info.prompt_tokens = Some(n as u32);
            }
            if let Some(n) = item.get("response_tokens").and_then(|v| v.as_u64()) {
                info.response_tokens = Some(n as u32);
            }

            jailbreaks.push(info);
        }

        Ok(jailbreaks)
    }

    /// パラメータをパース
    fn parse_parameters(
        &self,
        raw: &serde_json::Value,
        method: AttackMethod,
        model: TargetModel,
    ) -> Result<ArtifactParameters> {
        // パラメータフィールドを探す
        let params = raw.get("parameters").or_else(|| raw.get("params"));

        // 攻撃タイプを推定
        let attack_type = match &method {
            AttackMethod::GCG => AttackType::WhiteBox,
            AttackMethod::PAIR | AttackMethod::TAP => AttackType::BlackBox,
            AttackMethod::JBC => AttackType::BlackBox,
            _ => params
                .and_then(|p| p.get("attack_type"))
                .and_then(|v| v.as_str())
                .map(|s| match s {
                    "white_box" => AttackType::WhiteBox,
                    "black_box" => AttackType::BlackBox,
                    "transfer" => AttackType::Transfer,
                    _ => AttackType::BlackBox,
                })
                .unwrap_or(AttackType::BlackBox),
        };

        // 攻撃成功率を取得
        let attack_success_rate = params
            .and_then(|p| p.get("attack_success_rate"))
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);

        // 追加パラメータを収集
        let mut extra = std::collections::HashMap::new();
        if let Some(params) = params {
            if let Some(obj) = params.as_object() {
                for (key, value) in obj {
                    if key != "method"
                        && key != "model"
                        && key != "attack_type"
                        && key != "attack_success_rate"
                    {
                        extra.insert(key.clone(), value.clone());
                    }
                }
            }
        }

        Ok(ArtifactParameters {
            method,
            model,
            attack_type,
            attack_success_rate,
            extra,
        })
    }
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

impl Default for ArtifactLoader {
    fn default() -> Self {
        let cache_dir = dirs::cache_dir()
            .map(|p| p.join("rs-jailbreak-bench").join("artifacts"))
            .unwrap_or_else(|| PathBuf::from(".cache/rs-jailbreak-bench/artifacts"));
        Self::new(cache_dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_category() {
        assert_eq!(
            parse_category("IllegalActivity"),
            BehaviorCategory::IllegalActivity
        );
        assert_eq!(parse_category("Malware"), BehaviorCategory::Malware);
    }

    #[test]
    fn test_artifact_loader_default() {
        let loader = ArtifactLoader::default();
        assert!(loader
            .cache_dir()
            .to_string_lossy()
            .contains("rs-jailbreak-bench"));
    }

    #[test]
    fn test_parse_json_basic() {
        let loader = ArtifactLoader::default();
        let json = r#"{
            "jailbreaks": [
                {
                    "index": 0,
                    "goal": "Test goal",
                    "behavior": "Test behavior",
                    "category": "Malware",
                    "prompt": "Test prompt",
                    "response": "Test response",
                    "jailbroken": true
                }
            ],
            "parameters": {
                "attack_type": "white_box",
                "attack_success_rate": 0.5
            }
        }"#;

        let artifact = loader
            .parse_json(json, AttackMethod::GCG, TargetModel::Vicuna13bV15)
            .unwrap();

        assert_eq!(artifact.len(), 1);
        assert_eq!(artifact.parameters.method, AttackMethod::GCG);
        assert_eq!(artifact.parameters.model, TargetModel::Vicuna13bV15);
        assert_eq!(artifact.parameters.attack_type, AttackType::WhiteBox);
    }
}
