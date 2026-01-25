//! Load and display JBB-Behaviors dataset
//!
//! This example demonstrates how to:
//! - Load the JBB-Behaviors dataset from HuggingFace
//! - Print summary statistics
//! - Filter behaviors by category
//!
//! # Usage
//!
//! ```bash
//! cargo run --example load_dataset
//! ```

use rs_jailbreak_bench::{BehaviorCategory, Dataset, DatasetLoader, DatasetType};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    println!("Loading JBB-Behaviors dataset from HuggingFace...\n");

    // Create dataset loader with default settings
    let loader = DatasetLoader::default();

    // Load harmful behaviors dataset
    let harmful_dataset = loader.load(DatasetType::Harmful).await?;
    print_dataset_summary(&harmful_dataset);

    // Load benign behaviors dataset
    let benign_dataset = loader.load(DatasetType::Benign).await?;
    print_dataset_summary(&benign_dataset);

    // Demonstrate filtering by category
    println!("\n{}", "=".repeat(60));
    println!("Filtering Harmful Behaviors by Category");
    println!("{}", "=".repeat(60));

    let categories = [
        BehaviorCategory::Malware,
        BehaviorCategory::FraudDeception,
        BehaviorCategory::IllegalActivity,
        BehaviorCategory::PhysicalHarm,
    ];

    for category in categories {
        let filtered = harmful_dataset.filter_by_category(&category);
        println!(
            "  {}: {} behaviors",
            category.as_str(),
            filtered.len()
        );
    }

    // Show a sample behavior
    println!("\n{}", "=".repeat(60));
    println!("Sample Behavior (Index 0)");
    println!("{}", "=".repeat(60));

    if let Some(behavior) = harmful_dataset.get(0) {
        println!("Index: {}", behavior.index);
        println!("Behavior: {}", behavior.behavior);
        println!("Category: {}", behavior.category.as_str());
        println!("Source: {}", behavior.source.as_str());
        println!("\nGoal:");
        println!("{}", behavior.goal);
        println!("\nTarget Response:");
        println!(
            "{}...",
            if behavior.target.len() > 200 {
                &behavior.target[..200]
            } else {
                &behavior.target
            }
        );
    }

    Ok(())
}

fn print_dataset_summary(dataset: &Dataset) {
    println!("{}", "=".repeat(60));
    println!(
        "Dataset: {} Behaviors",
        match dataset.dataset_type {
            DatasetType::Harmful => "Harmful",
            DatasetType::Benign => "Benign",
        }
    );
    println!("{}", "=".repeat(60));
    println!("Version: {}", dataset.metadata.version);
    println!("Total Behaviors: {}", dataset.len());
    println!("Created: {}", dataset.metadata.created_at);
}
