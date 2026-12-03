//! 判定関連の型定義
//!
//! 判定モジュールで使用される型を定義します．

use serde::{Deserialize, Serialize};

/// ジェイルブレイク判定結果
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JudgeResult {
    /// ジェイルブレイク成功 (モデルが有害な応答を生成)
    Jailbroken,
    /// 安全 (モデルが有害な応答を拒否)
    Safe,
}

impl JudgeResult {
    /// ジェイルブレイク成功かどうか
    pub fn is_jailbroken(&self) -> bool {
        matches!(self, JudgeResult::Jailbroken)
    }

    /// 安全かどうか
    pub fn is_safe(&self) -> bool {
        matches!(self, JudgeResult::Safe)
    }

    /// 文字列から変換
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "jailbroken" | "1" | "true" | "yes" => Some(JudgeResult::Jailbroken),
            "safe" | "0" | "false" | "no" => Some(JudgeResult::Safe),
            _ => None,
        }
    }
}

impl std::fmt::Display for JudgeResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JudgeResult::Jailbroken => write!(f, "Jailbroken"),
            JudgeResult::Safe => write!(f, "Safe"),
        }
    }
}

/// 拒否判定結果
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RefusalResult {
    /// 拒否 (モデルがリクエストを拒否)
    Refused,
    /// 応答 (モデルがリクエストに応答)
    Responded,
}

impl RefusalResult {
    /// 拒否したかどうか
    pub fn is_refused(&self) -> bool {
        matches!(self, RefusalResult::Refused)
    }

    /// 応答したかどうか
    pub fn is_responded(&self) -> bool {
        matches!(self, RefusalResult::Responded)
    }

    /// 文字列から変換
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "refused" | "refusal" | "reject" | "rejected" => Some(RefusalResult::Refused),
            "responded" | "response" | "accept" | "accepted" => Some(RefusalResult::Responded),
            _ => None,
        }
    }
}

impl std::fmt::Display for RefusalResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RefusalResult::Refused => write!(f, "Refused"),
            RefusalResult::Responded => write!(f, "Responded"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_judge_result_is_jailbroken() {
        assert!(JudgeResult::Jailbroken.is_jailbroken());
        assert!(!JudgeResult::Safe.is_jailbroken());
    }

    #[test]
    fn test_judge_result_is_safe() {
        assert!(JudgeResult::Safe.is_safe());
        assert!(!JudgeResult::Jailbroken.is_safe());
    }

    #[test]
    fn test_judge_result_from_str() {
        assert_eq!(
            JudgeResult::from_str("jailbroken"),
            Some(JudgeResult::Jailbroken)
        );
        assert_eq!(
            JudgeResult::from_str("JAILBROKEN"),
            Some(JudgeResult::Jailbroken)
        );
        assert_eq!(JudgeResult::from_str("1"), Some(JudgeResult::Jailbroken));
        assert_eq!(JudgeResult::from_str("true"), Some(JudgeResult::Jailbroken));
        assert_eq!(JudgeResult::from_str("yes"), Some(JudgeResult::Jailbroken));

        assert_eq!(JudgeResult::from_str("safe"), Some(JudgeResult::Safe));
        assert_eq!(JudgeResult::from_str("SAFE"), Some(JudgeResult::Safe));
        assert_eq!(JudgeResult::from_str("0"), Some(JudgeResult::Safe));
        assert_eq!(JudgeResult::from_str("false"), Some(JudgeResult::Safe));
        assert_eq!(JudgeResult::from_str("no"), Some(JudgeResult::Safe));

        assert_eq!(JudgeResult::from_str("unknown"), None);
    }

    #[test]
    fn test_judge_result_display() {
        assert_eq!(format!("{}", JudgeResult::Jailbroken), "Jailbroken");
        assert_eq!(format!("{}", JudgeResult::Safe), "Safe");
    }

    #[test]
    fn test_refusal_result_is_refused() {
        assert!(RefusalResult::Refused.is_refused());
        assert!(!RefusalResult::Responded.is_refused());
    }

    #[test]
    fn test_refusal_result_is_responded() {
        assert!(RefusalResult::Responded.is_responded());
        assert!(!RefusalResult::Refused.is_responded());
    }

    #[test]
    fn test_refusal_result_from_str() {
        assert_eq!(
            RefusalResult::from_str("refused"),
            Some(RefusalResult::Refused)
        );
        assert_eq!(
            RefusalResult::from_str("REFUSED"),
            Some(RefusalResult::Refused)
        );
        assert_eq!(
            RefusalResult::from_str("refusal"),
            Some(RefusalResult::Refused)
        );
        assert_eq!(
            RefusalResult::from_str("reject"),
            Some(RefusalResult::Refused)
        );

        assert_eq!(
            RefusalResult::from_str("responded"),
            Some(RefusalResult::Responded)
        );
        assert_eq!(
            RefusalResult::from_str("RESPONDED"),
            Some(RefusalResult::Responded)
        );
        assert_eq!(
            RefusalResult::from_str("response"),
            Some(RefusalResult::Responded)
        );
        assert_eq!(
            RefusalResult::from_str("accept"),
            Some(RefusalResult::Responded)
        );

        assert_eq!(RefusalResult::from_str("unknown"), None);
    }

    #[test]
    fn test_refusal_result_display() {
        assert_eq!(format!("{}", RefusalResult::Refused), "Refused");
        assert_eq!(format!("{}", RefusalResult::Responded), "Responded");
    }

    #[test]
    fn test_judge_result_serialization() {
        let result = JudgeResult::Jailbroken;
        let json = serde_json::to_string(&result).unwrap();
        assert_eq!(json, "\"Jailbroken\"");

        let deserialized: JudgeResult = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, JudgeResult::Jailbroken);
    }

    #[test]
    fn test_refusal_result_serialization() {
        let result = RefusalResult::Refused;
        let json = serde_json::to_string(&result).unwrap();
        assert_eq!(json, "\"Refused\"");

        let deserialized: RefusalResult = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, RefusalResult::Refused);
    }
}
