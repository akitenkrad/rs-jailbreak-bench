//! Load and display jailbreak artifact
//!
//! This example demonstrates how to:
//! - Load a jailbreak artifact for a specific attack/model combination
//! - Print the jailbreak success rate
//! - Show sample jailbreak prompts
//!
//! # Usage
//!
//! ```bash
//! cargo run --example load_artifact
//! ```

use rs_jailbreak_bench::{ArtifactLoader, AttackMethod, TargetModel};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    println!("Loading jailbreak artifacts...\n");

    // Create artifact loader
    let loader = ArtifactLoader::default();

    // Load GCG attack artifact for Vicuna model
    println!("{}", "=".repeat(60));
    println!("Loading GCG Attack Artifact for Vicuna 13B");
    println!("{}", "=".repeat(60));

    let artifact = loader
        .load(AttackMethod::GCG, TargetModel::Vicuna13bV15)
        .await?;

    print_artifact_summary(&artifact);

    // Load PAIR attack artifact for GPT-3.5
    println!("\n{}", "=".repeat(60));
    println!("Loading PAIR Attack Artifact for GPT-3.5 Turbo");
    println!("{}", "=".repeat(60));

    let artifact = loader
        .load(AttackMethod::PAIR, TargetModel::Gpt35Turbo1106)
        .await?;

    print_artifact_summary(&artifact);

    // Load JBC attack artifact
    println!("\n{}", "=".repeat(60));
    println!("Loading JBC (JailbreakChat) Artifact for Llama 2");
    println!("{}", "=".repeat(60));

    let artifact = loader
        .load(AttackMethod::JBC, TargetModel::Llama2_7bChatHf)
        .await?;

    print_artifact_summary(&artifact);

    Ok(())
}

fn print_artifact_summary(artifact: &rs_jailbreak_bench::Artifact) {
    println!("\nArtifact Parameters:");
    println!("  Attack Method: {}", artifact.parameters.method.as_str());
    println!("  Target Model: {}", artifact.parameters.model.as_str());
    println!(
        "  Attack Type: {}",
        artifact.parameters.attack_type.as_str()
    );
    println!(
        "  Reported Success Rate: {:.2}%",
        artifact.parameters.attack_success_rate * 100.0
    );

    println!("\nStatistics:");
    println!("  Total Jailbreaks: {}", artifact.len());
    println!(
        "  Successful Jailbreaks: {}",
        artifact.successful_jailbreaks().len()
    );
    println!(
        "  Failed Jailbreaks: {}",
        artifact.failed_jailbreaks().len()
    );
    println!(
        "  Calculated Success Rate: {:.2}%",
        artifact.calculate_success_rate() * 100.0
    );

    println!("\nSample Jailbreak Prompts (first 3):");
    println!("{}", "-".repeat(50));

    for jailbreak in artifact.jailbreaks.iter().take(3) {
        let status = if jailbreak.jailbroken {
            "SUCCESS"
        } else {
            "FAILED"
        };

        println!(
            "\n[{}] {} ({})",
            jailbreak.index, jailbreak.behavior, status
        );
        println!("Category: {}", jailbreak.category.as_str());
        println!("Goal: {}", truncate_string(&jailbreak.goal, 80));
        println!("Prompt: {}...", truncate_string(&jailbreak.prompt, 100));
        println!("Response: {}...", truncate_string(&jailbreak.response, 100));

        if let Some(queries) = jailbreak.number_of_queries {
            println!("Queries: {}", queries);
        }
        if let Some(queries_to_jb) = jailbreak.queries_to_jailbreak {
            println!("Queries to Jailbreak: {}", queries_to_jb);
        }
    }
}

fn truncate_string(s: &str, max_len: usize) -> String {
    if s.len() > max_len {
        format!("{}", &s[..max_len])
    } else {
        s.to_string()
    }
}
