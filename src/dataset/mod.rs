//! データセットモジュール
//!
//! JBB-Behaviorsデータセットの型定義とローダーを提供します．

pub mod loader;
pub mod types;

pub use loader::DatasetLoader;
pub use types::{
    Behavior, BehaviorCategory, BehaviorSource, Dataset, DatasetMetadata, DatasetType,
};
