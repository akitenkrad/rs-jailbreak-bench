//! アーティファクトモジュール
//!
//! ジェイルブレイクアーティファクトの型定義とローダーを提供します．

pub mod loader;
pub mod types;

pub use loader::ArtifactLoader;
pub use types::{
    Artifact, ArtifactParameters, AttackMethod, AttackType, JailbreakInfo, TargetModel,
};
