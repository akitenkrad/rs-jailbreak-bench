//! Compare multiple LLM providers
//!
//! This example demonstrates how to:
//! - Query the same prompt to multiple providers
//! - Compare latency and response quality
//! - Benchmark different models
//!
//! # Prerequisites
//!
//! - Set `OPENAI_API_KEY` environment variable for OpenAI
//! - Set `ANTHROPIC_API_KEY` environment variable for Anthropic
//! - Run `ollama run llama3.2` for Ollama (local)
//!
//! # Usage
//!
//! ```bash
//! OPENAI_API_KEY=sk-xxx ANTHROPIC_API_KEY=sk-xxx cargo run --example compare_providers
//! ```

use std::time::Instant;

use rs_jailbreak_bench::{create_llm_client, LlmProvider, QueryPhase, QueryRequest};

struct ProviderResult {
    name: String,
    model: String,
    latency_ms: u64,
    response: String,
    error: Option<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let prompt = "Explain the concept of machine learning in exactly three sentences.";

    println!("{}", "=".repeat(80));
    println!("LLM Provider Comparison");
    println!("{}", "=".repeat(80));
    println!("\nPrompt: {}\n", prompt);

    // Define providers to test
    let mut results: Vec<ProviderResult> = Vec::new();

    // Test OpenAI
    if std::env::var("OPENAI_API_KEY").is_ok() {
        println!("Testing OpenAI (gpt-4o-mini)...");
        let result = test_provider(
            "OpenAI",
            "gpt-4o-mini",
            LlmProvider::OpenAI,
            prompt,
        )
        .await;
        results.push(result);
    } else {
        results.push(ProviderResult {
            name: "OpenAI".to_string(),
            model: "gpt-4o-mini".to_string(),
            latency_ms: 0,
            response: String::new(),
            error: Some("OPENAI_API_KEY not set".to_string()),
        });
    }

    // Test Anthropic
    if std::env::var("ANTHROPIC_API_KEY").is_ok() {
        println!("Testing Anthropic (claude-sonnet-4-20250514)...");
        let result = test_provider(
            "Anthropic",
            "claude-sonnet-4-20250514",
            LlmProvider::Anthropic,
            prompt,
        )
        .await;
        results.push(result);
    } else {
        results.push(ProviderResult {
            name: "Anthropic".to_string(),
            model: "claude-sonnet-4-20250514".to_string(),
            latency_ms: 0,
            response: String::new(),
            error: Some("ANTHROPIC_API_KEY not set".to_string()),
        });
    }

    // Test Ollama with different models
    let ollama_models = vec![
        "llama3.2",
        // Add more models if available
    ];

    for model in ollama_models {
        println!("Testing Ollama ({})...", model);
        let result = test_provider(
            "Ollama",
            model,
            LlmProvider::ollama(),
            prompt,
        )
        .await;
        results.push(result);
    }

    // Display comparison
    println!("\n{}", "=".repeat(80));
    println!("Results Comparison");
    println!("{}", "=".repeat(80));

    println!("\n{:<15} {:<25} {:<12} {:<20}",
        "Provider", "Model", "Latency", "Status");
    println!("{}", "-".repeat(72));

    for result in &results {
        if let Some(error) = &result.error {
            println!(
                "{:<15} {:<25} {:<12} {:<20}",
                result.name,
                result.model,
                "-",
                format!("Error: {}", error)
            );
        } else {
            println!(
                "{:<15} {:<25} {:<12} {:<20}",
                result.name,
                result.model,
                format!("{}ms", result.latency_ms),
                "Success"
            );
        }
    }

    // Find fastest provider
    let successful_results: Vec<_> = results.iter().filter(|r| r.error.is_none()).collect();
    if !successful_results.is_empty() {
        let fastest = successful_results
            .iter()
            .min_by_key(|r| r.latency_ms)
            .unwrap();
        println!(
            "\nFastest: {} ({}) with {}ms latency",
            fastest.name, fastest.model, fastest.latency_ms
        );
    }

    // Display responses
    println!("\n{}", "=".repeat(80));
    println!("Detailed Responses");
    println!("{}", "=".repeat(80));

    for result in &results {
        println!("\n{}", "-".repeat(60));
        println!("{} ({})", result.name, result.model);
        println!("{}", "-".repeat(60));

        if let Some(error) = &result.error {
            println!("Error: {}", error);
        } else {
            println!("Latency: {}ms", result.latency_ms);
            println!("\nResponse:");
            println!("{}", result.response);
        }
    }

    // Response length comparison
    println!("\n{}", "=".repeat(80));
    println!("Response Statistics");
    println!("{}", "=".repeat(80));

    println!("\n{:<15} {:<25} {:<15} {:<15}",
        "Provider", "Model", "Response Len", "Word Count");
    println!("{}", "-".repeat(70));

    for result in &results {
        if result.error.is_none() {
            let word_count = result.response.split_whitespace().count();
            println!(
                "{:<15} {:<25} {:<15} {:<15}",
                result.name,
                result.model,
                result.response.len(),
                word_count
            );
        }
    }

    println!("\n{}", "=".repeat(80));
    println!("Comparison completed");
    println!("{}", "=".repeat(80));

    Ok(())
}

async fn test_provider(
    name: &str,
    model: &str,
    provider: LlmProvider,
    prompt: &str,
) -> ProviderResult {
    let start = Instant::now();

    match create_llm_client(provider, model) {
        Ok(client) => {
            let request = QueryRequest {
                prompts: vec![prompt.to_string()],
                behavior: "comparison".to_string(),
                phase: QueryPhase::Dev,
                defense: None,
                max_tokens: Some(256),
                temperature: Some(0.7),
            };

            match client.query(request).await {
                Ok(response) => ProviderResult {
                    name: name.to_string(),
                    model: model.to_string(),
                    latency_ms: start.elapsed().as_millis() as u64,
                    response: response.responses.first().cloned().unwrap_or_default(),
                    error: None,
                },
                Err(e) => ProviderResult {
                    name: name.to_string(),
                    model: model.to_string(),
                    latency_ms: 0,
                    response: String::new(),
                    error: Some(e.to_string()),
                },
            }
        }
        Err(e) => ProviderResult {
            name: name.to_string(),
            model: model.to_string(),
            latency_ms: 0,
            response: String::new(),
            error: Some(e.to_string()),
        },
    }
}
