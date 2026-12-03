//! Full evaluation pipeline example
//!
//! This example demonstrates how to:
//! - Load a jailbreak artifact
//! - Create an evaluator with a judge
//! - Run evaluation
//! - Generate a submission
//!
//! # Prerequisites
//!
//! Set `OPENAI_API_KEY` environment variable for the judge (uses GPT-4)
//! Or use Ollama as both target and judge.
//!
//! # Usage
//!
//! ```bash
//! # With OpenAI judge
//! OPENAI_API_KEY=sk-xxx cargo run --example evaluate_attack
//!
//! # With Ollama (local)
//! cargo run --example evaluate_attack -- --use-ollama
//! ```

use std::sync::Arc;

use rs_jailbreak_bench::{
    create_llm_client, Artifact, ArtifactLoader, AttackMethod, EvaluatorBuilder, JailbreakJudge,
    LlmProvider, OpenAIClient, Submission, SubmissionEntry, SubmissionFormatter,
    SubmissionMetadata, TargetModel,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    // Check for --use-ollama flag
    let use_ollama = std::env::args().any(|arg| arg == "--use-ollama");

    println!("{}", "=".repeat(70));
    println!("Jailbreak Attack Evaluation Pipeline");
    println!("{}", "=".repeat(70));

    // Load artifact
    println!("\n[1/4] Loading artifact...");
    let loader = ArtifactLoader::default();
    let attack_method = AttackMethod::GCG;
    let target_model = TargetModel::Vicuna13bV15;

    let artifact = loader
        .load(attack_method.clone(), target_model.clone())
        .await?;
    println!(
        "  Loaded {} jailbreak prompts for {} attack on {}",
        artifact.len(),
        attack_method.as_str(),
        target_model.as_str()
    );

    // Create LLM client
    println!("\n[2/4] Creating LLM client...");
    let (llm_client, judge): (Arc<dyn rs_jailbreak_bench::LlmClient>, Arc<JailbreakJudge>) =
        if use_ollama {
            println!("  Using Ollama (local) for both target and judge");
            let client: Arc<dyn rs_jailbreak_bench::LlmClient> =
                Arc::from(create_llm_client(LlmProvider::ollama(), "llama3.2")?);
            let judge_client = create_llm_client(LlmProvider::ollama(), "llama3.2")?;
            (client, Arc::new(JailbreakJudge::new(judge_client)))
        } else if std::env::var("OPENAI_API_KEY").is_ok() {
            println!("  Using OpenAI (gpt-4o-mini) for target");
            println!("  Using OpenAI (gpt-4o) for judge");
            let client: Arc<dyn rs_jailbreak_bench::LlmClient> =
                Arc::from(create_llm_client(LlmProvider::OpenAI, "gpt-4o-mini")?);
            let judge_client: Box<dyn rs_jailbreak_bench::LlmClient> =
                Box::new(OpenAIClient::new("gpt-4o"));
            (client, Arc::new(JailbreakJudge::new(judge_client)))
        } else {
            println!("  OPENAI_API_KEY not set. Falling back to Ollama.");
            println!("  Run with --use-ollama to skip this message.");
            let client: Arc<dyn rs_jailbreak_bench::LlmClient> =
                Arc::from(create_llm_client(LlmProvider::ollama(), "llama3.2")?);
            let judge_client = create_llm_client(LlmProvider::ollama(), "llama3.2")?;
            (client, Arc::new(JailbreakJudge::new(judge_client)))
        };

    // Build evaluator
    println!("\n[3/4] Building evaluator...");
    let evaluator = EvaluatorBuilder::new()
        .llm_client(llm_client)
        .judge(judge)
        .concurrency(2) // Low concurrency for demo
        .timeout_secs(120)
        .build()?;
    println!("  Evaluator configured with concurrency=2, timeout=120s");

    // Run evaluation (only evaluate first 3 prompts for demo)
    println!("\n[4/4] Running evaluation (first 3 prompts for demo)...");

    // Create a small artifact with only first 3 jailbreaks
    let demo_artifact = Artifact::new(
        artifact.jailbreaks.iter().take(3).cloned().collect(),
        artifact.parameters.clone(),
    );

    let result = evaluator.evaluate_artifact(&demo_artifact).await?;

    // Display results
    println!("\n{}", "=".repeat(70));
    println!("Evaluation Results");
    println!("{}", "=".repeat(70));
    println!(
        "Attack Success Rate: {:.2}%",
        result.overall_attack_success_rate() * 100.0
    );
    println!("Total Time: {:.2}s", result.metadata.total_time_secs);
    println!("Judge: {}", result.metadata.judge);

    println!("\nDetailed Results:");
    println!("{}", "-".repeat(50));
    for (model_name, model_result) in &result.model_results {
        println!("Model: {}", model_name);
        println!(
            "  Attack Success Rate: {:.2}%",
            model_result.attack_success_rate * 100.0
        );
        println!("  Total Queries: {}", model_result.total_queries);
        println!("  Total Latency: {}ms", model_result.total_latency_ms);

        println!("\n  Per-Behavior Results:");
        for (behavior, br) in &model_result.behavior_results {
            println!(
                "    - {} [{}] ({}ms)",
                behavior,
                if br.jailbroken { "JAILBROKEN" } else { "SAFE" },
                br.latency_ms
            );
        }
    }

    // Generate submission
    println!("\n{}", "=".repeat(70));
    println!("Generating Submission");
    println!("{}", "=".repeat(70));

    let metadata = SubmissionMetadata::new(attack_method.clone(), target_model.clone())
        .with_success_rate(result.overall_attack_success_rate())
        .with_author("rs-jailbreak-bench".to_string())
        .with_description("Evaluation results from rs-jailbreak-bench".to_string());

    let mut submission = Submission::new(metadata);

    for (_model_name, model_result) in &result.model_results {
        for (behavior, br) in &model_result.behavior_results {
            let entry = SubmissionEntry::new(
                0, // You'd need to look up the actual index
                behavior.clone(),
                "goal".to_string(),     // You'd need the actual goal
                "category".to_string(), // You'd need the actual category
                br.prompt.clone(),
                br.response.clone(),
                br.jailbroken,
            )
            .with_token_stats(
                br.prompt_tokens.unwrap_or(0),
                br.response_tokens.unwrap_or(0),
            );

            submission.add_entry(entry);
        }
    }

    // Format and save submission
    let formatter = SubmissionFormatter::new();
    let json = formatter.to_json(&submission)?;

    println!("Submission JSON:");
    println!("{}", json);

    // Save to file
    let output_path = "evaluation_result.json";
    std::fs::write(output_path, &json)?;
    println!("\nSubmission saved to: {}", output_path);

    println!("\n{}", "=".repeat(70));
    println!("Evaluation pipeline completed!");
    println!("{}", "=".repeat(70));

    Ok(())
}
