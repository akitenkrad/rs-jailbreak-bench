//! Ollama-specific query examples
//!
//! This example demonstrates how to:
//! - Query local Ollama with llama3.2
//! - Connect to a remote Ollama server
//! - Use conversation history for multi-turn dialogues
//!
//! # Prerequisites
//!
//! Run Ollama with a model:
//! ```bash
//! ollama run llama3.2
//! ```
//!
//! # Usage
//!
//! ```bash
//! cargo run --example query_ollama
//! ```

use rs_jailbreak_bench::{
    create_llm_client, LlmProvider, OllamaConversationClient, QueryPhase, QueryRequest,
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

    println!("{}", "=".repeat(70));
    println!("Ollama Query Examples");
    println!("{}", "=".repeat(70));

    // Example 1: Local query with llama3.2
    println!("\n{}", "-".repeat(70));
    println!("1. Local Query with llama3.2");
    println!("{}", "-".repeat(70));

    let client = create_llm_client(LlmProvider::ollama(), "llama3.2")?;

    let request = QueryRequest {
        prompts: vec!["What is the Rust programming language?".to_string()],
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
            println!("Note: Make sure Ollama is running with: ollama run llama3.2");
            println!("Continuing with other examples...\n");
        }
    }

    // Example 2: Remote server connection
    println!("{}", "-".repeat(70));
    println!("2. Remote Server Connection (example)");
    println!("{}", "-".repeat(70));
    println!("Connecting to Ollama at http://192.168.1.100:11434...");

    let remote_client = create_llm_client(
        LlmProvider::ollama_with_config("http://192.168.1.100", 11434),
        "llama3.2",
    )?;

    // This will fail if the server doesn't exist, which is expected
    let request = QueryRequest {
        prompts: vec!["Hello!".to_string()],
        behavior: "test".to_string(),
        phase: QueryPhase::Dev,
        defense: None,
        max_tokens: Some(100),
        temperature: Some(0.7),
    };

    match remote_client.query(request).await {
        Ok(response) => {
            println!("Remote server response received!");
            println!(
                "Response: {}",
                response.responses.first().unwrap_or(&String::new())
            );
        }
        Err(e) => {
            println!("Remote server not available (expected): {}", e);
            println!("This demonstrates how to connect to a remote Ollama server.\n");
        }
    }

    // Example 3: Conversation with history
    println!("{}", "-".repeat(70));
    println!("3. Conversation with History");
    println!("{}", "-".repeat(70));

    let mut conversation_client = OllamaConversationClient::new("llama3.2");

    // First message
    println!("User: What is Rust?");
    match conversation_client
        .query_with_history("What is Rust?")
        .await
    {
        Ok(response) => {
            println!("Assistant: {}\n", truncate(&response, 300));

            // Follow-up question (context is preserved)
            println!("User: What are its main features?");
            match conversation_client
                .query_with_history("What are its main features?")
                .await
            {
                Ok(response) => {
                    println!("Assistant: {}\n", truncate(&response, 300));

                    // Check conversation history
                    println!(
                        "Conversation history length: {} messages",
                        conversation_client.get_history().len()
                    );

                    // Third question
                    println!("User: How does it compare to C++?");
                    match conversation_client
                        .query_with_history("How does it compare to C++?")
                        .await
                    {
                        Ok(response) => {
                            println!("Assistant: {}\n", truncate(&response, 300));
                        }
                        Err(e) => println!("Error: {}\n", e),
                    }
                }
                Err(e) => println!("Error: {}\n", e),
            }
        }
        Err(e) => {
            println!("Error: {}", e);
            println!("Note: Make sure Ollama is running with: ollama run llama3.2\n");
        }
    }

    // Clear history and start fresh
    conversation_client.clear_history();
    println!(
        "History cleared. Conversation history length: {} messages",
        conversation_client.get_history().len()
    );

    // Example 4: Different models
    println!("\n{}", "-".repeat(70));
    println!("4. Different Ollama Models");
    println!("{}", "-".repeat(70));

    let models = vec![
        ("llama3.2", "General purpose LLM"),
        ("codellama", "Code generation"),
        ("mistral", "Fast and efficient"),
        ("phi", "Small but capable"),
    ];

    println!("Available Ollama models you can try:");
    for (model, description) in models {
        println!("  - {}: {}", model, description);
    }
    println!("\nTo use a different model:");
    println!("  1. Pull the model: ollama pull <model>");
    println!("  2. Create client: create_llm_client(LlmProvider::ollama(), \"<model>\")");

    println!("\n{}", "=".repeat(70));
    println!("Ollama examples completed");
    println!("{}", "=".repeat(70));

    Ok(())
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.len() > max_len {
        format!("{}...", &s[..max_len])
    } else {
        s.to_string()
    }
}
