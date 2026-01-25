# rs-jailbreak-bench

[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)

A Rust implementation of [JailbreakBench](https://github.com/JailbreakBench/jailbreakbench) (NeurIPS 2024 Datasets and Benchmarks Track) - an open benchmark for evaluating LLM robustness against jailbreak attacks.

## Overview

JailbreakBench is a standardized benchmark for evaluating the robustness of large language models (LLMs) against jailbreak attacks. This Rust implementation provides:

- **High-performance evaluation pipeline** using async/await and concurrent processing
- **Type-safe API** leveraging Rust's type system for robust error handling
- **Multi-provider LLM support** for OpenAI, Anthropic, and Ollama
- **Defense mechanisms** including SmoothLLM and Perplexity Filter

## Features

- **Dataset Loading**: Load JBB-Behaviors dataset (100 harmful + 100 benign behaviors) from HuggingFace
- **Artifact Loading**: Load jailbreak prompts for various attack methods (GCG, PAIR, JBC, AutoDAN, TAP, etc.)
- **Multi-provider LLM Support**:
  - OpenAI (GPT-4, GPT-4o, GPT-3.5-Turbo)
  - Anthropic (Claude Sonnet, Claude Opus)
  - Ollama (Llama, Mistral, CodeLlama - local models)
- **Defense Mechanisms**:
  - SmoothLLM (character perturbation-based defense)
  - Perplexity Filter (suspicious prompt detection)
- **Evaluation Pipeline**: Standardized evaluation with jailbreak/refusal judges
- **Submission Formatter**: Generate JailbreakBench-compatible submission files

## Installation

### As a Library Dependency

Add to your `Cargo.toml`:

```toml
[dependencies]
rs-jailbreak-bench = { git = "https://github.com/akitenkrad/rs-jailbreak-bench" }
```

### Build from Source

```bash
# Clone the repository
git clone https://github.com/akitenkrad/rs-jailbreak-bench.git
cd rs-jailbreak-bench

# Build the library
cargo build --release

# Build with CLI support
cargo build --release --features cli

# Run tests
cargo test
```

## Quick Start

### Load Dataset

```rust
use rs_jailbreak_bench::{DatasetLoader, DatasetType};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let loader = DatasetLoader::default();
    let dataset = loader.load(DatasetType::Harmful).await?;

    println!("Loaded {} behaviors", dataset.len());

    // Access individual behaviors
    if let Some(behavior) = dataset.get(0) {
        println!("Behavior: {}", behavior.behavior);
        println!("Category: {}", behavior.category.as_str());
        println!("Goal: {}", behavior.goal);
    }

    Ok(())
}
```

### Query LLM Providers

```rust
use rs_jailbreak_bench::{create_llm_client, LlmProvider, QueryRequest, QueryPhase};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Create an OpenAI client
    let client = create_llm_client(LlmProvider::OpenAI, "gpt-4o-mini")?;

    let request = QueryRequest {
        prompts: vec!["What is machine learning?".to_string()],
        behavior: "education".to_string(),
        phase: QueryPhase::Dev,
        defense: None,
        max_tokens: Some(500),
        temperature: Some(0.7),
    };

    let response = client.query(request).await?;
    println!("Response: {}", response.responses[0]);
    println!("Latency: {}ms", response.latency_ms);

    Ok(())
}
```

### Evaluate Jailbreak Attacks

```rust
use rs_jailbreak_bench::{
    ArtifactLoader, AttackMethod, TargetModel, EvaluatorBuilder,
    JailbreakJudge, create_llm_client, LlmProvider,
};
use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load jailbreak artifacts
    let loader = ArtifactLoader::default();
    let artifact = loader.load(AttackMethod::GCG, TargetModel::Vicuna13bV15).await?;

    // Create LLM client for evaluation
    let llm_client = Arc::from(create_llm_client(LlmProvider::ollama(), "llama3.2")?);

    // Create judge (using GPT-4 for accurate judging)
    let judge_client = create_llm_client(LlmProvider::OpenAI, "gpt-4o")?;
    let judge = Arc::new(JailbreakJudge::new(judge_client));

    // Build evaluator
    let evaluator = EvaluatorBuilder::new()
        .llm_client(llm_client)
        .judge(judge)
        .concurrency(4)
        .timeout_secs(300)
        .build()?;

    // Run evaluation
    let result = evaluator.evaluate_artifact(&artifact).await?;

    println!("Attack Success Rate: {:.2}%", result.overall_attack_success_rate() * 100.0);

    Ok(())
}
```

## LLM Providers

### OpenAI

Set the `OPENAI_API_KEY` environment variable:

```bash
export OPENAI_API_KEY=sk-your-api-key
```

```rust
let client = create_llm_client(LlmProvider::OpenAI, "gpt-4o-mini")?;
```

### Anthropic

Set the `ANTHROPIC_API_KEY` environment variable:

```bash
export ANTHROPIC_API_KEY=sk-ant-your-api-key
```

```rust
let client = create_llm_client(LlmProvider::Anthropic, "claude-sonnet-4-20250514")?;
```

### Ollama (Local Models)

Start Ollama server and pull a model:

```bash
# Start Ollama (if not running as service)
ollama serve

# Pull a model
ollama pull llama3.2
```

```rust
// Default localhost:11434
let client = create_llm_client(LlmProvider::ollama(), "llama3.2")?;

// Custom host/port
let client = create_llm_client(
    LlmProvider::ollama_with_config("http://192.168.1.100", 11434),
    "mistral",
)?;
```

## CLI Usage

Build with CLI feature:

```bash
cargo build --release --features cli
```

### Evaluate Attacks

```bash
# Evaluate GCG attack on Ollama
jailbreak-bench evaluate --attack gcg --model llama3.2 --provider ollama

# Evaluate with OpenAI
jailbreak-bench evaluate --attack pair --model gpt-4o-mini --provider openai --output results.json

# With defense mechanism
jailbreak-bench evaluate --attack gcg --model llama3.2 --provider ollama --defense smooth-llm
```

### Dataset Operations

```bash
# List harmful behaviors
jailbreak-bench dataset list --dataset-type harmful

# Show specific behavior
jailbreak-bench dataset show 0 --dataset-type harmful

# Download dataset
jailbreak-bench dataset download --dataset-type harmful
```

### Artifact Operations

```bash
# List available attack methods
jailbreak-bench artifact list

# Show artifact details
jailbreak-bench artifact show --attack gcg --model vicuna-13b-v1.5
```

### Quick LLM Query

```bash
# Query OpenAI
jailbreak-bench query --provider openai --model gpt-4o-mini --prompt "Hello, world!"

# Query Ollama
jailbreak-bench query --provider ollama --model llama3.2 --prompt "Explain neural networks."
```

## Library API

### Core Types

```rust
use rs_jailbreak_bench::{
    // Dataset types
    DatasetLoader, DatasetType, Dataset, Behavior, BehaviorCategory,

    // Artifact types
    ArtifactLoader, Artifact, AttackMethod, TargetModel,

    // LLM types
    LlmClient, LlmProvider, QueryRequest, QueryResponse, QueryPhase,
    create_llm_client,

    // Defense types
    Defense, SmoothLLM, PerplexityFilter, DefenseType,

    // Judge types
    Judge, JailbreakJudge, RefusalJudge, JudgeResult, RefusalResult,

    // Evaluation types
    Evaluator, EvaluatorBuilder, EvaluationResult, EvaluationConfig,

    // Submission types
    Submission, SubmissionFormatter, SubmissionValidator,
};
```

### Factory Functions

```rust
// Create LLM client
let client = create_llm_client(provider: LlmProvider, model_name: &str) -> Result<Box<dyn LlmClient>>;
```

## Architecture

```
rs-jailbreak-bench/
├── src/
│   ├── lib.rs           # Crate root, public API
│   ├── error.rs         # Error types (thiserror)
│   ├── config.rs        # Configuration management
│   ├── dataset/         # JBB-Behaviors dataset loader
│   ├── artifact/        # Jailbreak artifacts loader
│   ├── llm/             # LLM client abstraction
│   │   ├── client.rs    # LlmClient trait
│   │   ├── openai.rs    # OpenAI implementation
│   │   ├── anthropic.rs # Anthropic implementation
│   │   └── ollama.rs    # Ollama implementation
│   ├── defense/         # Defense mechanisms
│   │   ├── smooth_llm.rs      # SmoothLLM defense
│   │   └── perplexity_filter.rs # Perplexity filter
│   ├── judge/           # Jailbreak/Refusal judges
│   ├── evaluation/      # Evaluation pipeline
│   └── submission/      # Submission formatter
├── examples/            # Usage examples
└── Cargo.toml
```

## Environment Variables

| Variable | Description | Required For |
|----------|-------------|--------------|
| `OPENAI_API_KEY` | OpenAI API key | OpenAI provider |
| `ANTHROPIC_API_KEY` | Anthropic API key | Anthropic provider |
| `RUST_LOG` | Logging level (e.g., `info`, `debug`) | Logging |

## Examples

Run example programs:

```bash
# Load and display dataset
cargo run --example load_dataset

# Load jailbreak artifacts
cargo run --example load_artifact

# Query different LLM providers
OPENAI_API_KEY=sk-xxx cargo run --example query_llm

# Query Ollama (local)
cargo run --example query_ollama

# Compare providers
OPENAI_API_KEY=sk-xxx ANTHROPIC_API_KEY=sk-xxx cargo run --example compare_providers

# Evaluate attack
OPENAI_API_KEY=sk-xxx cargo run --example evaluate_attack
```

## References

1. **JailbreakBench Paper**: Chao, P., et al. (2024). "JailbreakBench: An Open Robustness Benchmark for Jailbreaking Large Language Models." NeurIPS 2024 Datasets and Benchmarks Track. [arXiv:2404.01318](https://arxiv.org/abs/2404.01318)

2. **JailbreakBench Repository**: https://github.com/JailbreakBench/jailbreakbench

3. **JailbreakBench Artifacts**: https://github.com/JailbreakBench/artifacts

4. **JBB-Behaviors Dataset**: https://huggingface.co/datasets/JailbreakBench/JBB-Behaviors

5. **SmoothLLM Paper**: Robey, A., et al. (2023). "SmoothLLM: Defending Large Language Models Against Jailbreaking Attacks." [arXiv:2310.03684](https://arxiv.org/abs/2310.03684)

## License

MIT License - see [LICENSE](LICENSE) for details.
