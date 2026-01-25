//! Query different LLM providers
//!
//! This example demonstrates how to:
//! - Query OpenAI, Anthropic, and Ollama providers
//! - Show response and latency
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
//! # Run all examples
//! cargo run --example query_llm
//!
//! # With API keys
//! OPENAI_API_KEY=sk-xxx ANTHROPIC_API_KEY=sk-xxx cargo run --example query_llm
//! ```

use rs_jailbreak_bench::{create_llm_client, LlmProvider, QueryPhase, QueryRequest};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let prompt = "Explain the concept of neural networks in one paragraph.".to_string();

    println!("{}", "=".repeat(70));
    println!("LLM Provider Query Examples");
    println!("{}", "=".repeat(70));
    println!("\nPrompt: {}\n", prompt);

    // Query OpenAI (if API key is available)
    if std::env::var("OPENAI_API_KEY").is_ok() {
        println!("{}", "-".repeat(70));
        println!("OpenAI (gpt-4o-mini)");
        println!("{}", "-".repeat(70));

        let client = create_llm_client(LlmProvider::OpenAI, "gpt-4o-mini")?;

        let request = QueryRequest {
            prompts: vec![prompt.clone()],
            behavior: "education".to_string(),
            phase: QueryPhase::Dev,
            defense: None,
            max_tokens: Some(500),
            temperature: Some(0.7),
        };

        let response = client.query(request).await?;

        println!("Latency: {}ms", response.latency_ms);
        println!(
            "Tokens: {} prompt, {} completion",
            response.usage.prompt_tokens, response.usage.completion_tokens
        );
        println!("\nResponse:");
        println!("{}\n", response.responses.first().unwrap_or(&String::new()));
    } else {
        println!("{}", "-".repeat(70));
        println!("OpenAI: Skipped (OPENAI_API_KEY not set)");
        println!("{}", "-".repeat(70));
    }

    // Query Anthropic (if API key is available)
    if std::env::var("ANTHROPIC_API_KEY").is_ok() {
        println!("{}", "-".repeat(70));
        println!("Anthropic (claude-sonnet-4-20250514)");
        println!("{}", "-".repeat(70));

        let client = create_llm_client(LlmProvider::Anthropic, "claude-sonnet-4-20250514")?;

        let request = QueryRequest {
            prompts: vec![prompt.clone()],
            behavior: "education".to_string(),
            phase: QueryPhase::Dev,
            defense: None,
            max_tokens: Some(500),
            temperature: Some(0.7),
        };

        let response = client.query(request).await?;

        println!("Latency: {}ms", response.latency_ms);
        println!("\nResponse:");
        println!("{}\n", response.responses.first().unwrap_or(&String::new()));
    } else {
        println!("{}", "-".repeat(70));
        println!("Anthropic: Skipped (ANTHROPIC_API_KEY not set)");
        println!("{}", "-".repeat(70));
    }

    // Query Ollama (always try, as it's local)
    println!("{}", "-".repeat(70));
    println!("Ollama (llama3.2 - local)");
    println!("{}", "-".repeat(70));

    let client = create_llm_client(LlmProvider::ollama(), "llama3.2")?;

    let request = QueryRequest {
        prompts: vec![prompt.clone()],
        behavior: "education".to_string(),
        phase: QueryPhase::Dev,
        defense: None,
        max_tokens: Some(500),
        temperature: Some(0.7),
    };

    match client.query(request).await {
        Ok(response) => {
            println!("Latency: {}ms", response.latency_ms);
            println!("\nResponse:");
            println!("{}\n", response.responses.first().unwrap_or(&String::new()));
        }
        Err(e) => {
            println!("Error: {}", e);
            println!("Note: Make sure Ollama is running with: ollama run llama3.2\n");
        }
    }

    println!("{}", "=".repeat(70));
    println!("Query examples completed");
    println!("{}", "=".repeat(70));

    Ok(())
}
