# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

**rs-jailbreak-bench** is a Rust implementation of JailbreakBench (NeurIPS 2024 Datasets and Benchmarks Track) - an open benchmark for evaluating LLM robustness against jailbreak attacks.

**Implementation Status**: Core implementation complete (v0.5.0 equivalent). All major modules implemented and tested with 170 passing tests.

## Build Commands

```bash
cargo build              # Debug build
cargo build --release    # Optimized build
cargo build --features cli  # Build with CLI binary
cargo test               # Run all tests (170 tests)
cargo test <test_name>   # Run single test
cargo clippy             # Lint checking
cargo fmt                # Format code
cargo doc --open         # Generate and open docs
```

## Environment Variables

- `OPENAI_API_KEY` - Required for OpenAI provider
- `ANTHROPIC_API_KEY` - Required for Anthropic provider
- `RUST_LOG` - Logging level (tracing filter syntax)

Ollama requires no API key (local server at http://localhost:11434).

## Architecture

```
rs-jailbreak-bench/
├── src/
│   ├── lib.rs           # Crate root, public API, create_llm_client()
│   ├── error.rs         # Error types (thiserror)
│   ├── config.rs        # Configuration management
│   ├── dataset/         # JBB-Behaviors loader (100 harmful + 100 benign)
│   │   ├── types.rs     # Behavior, BehaviorCategory, DatasetType
│   │   └── loader.rs    # DatasetLoader (HuggingFace)
│   ├── artifact/        # Jailbreak prompts by attack method
│   │   ├── types.rs     # AttackMethod, TargetModel, JailbreakInfo
│   │   └── loader.rs    # ArtifactLoader (HuggingFace)
│   ├── llm/             # LLM client abstraction
│   │   ├── client.rs    # LlmClient trait
│   │   ├── types.rs     # LlmProvider, QueryRequest, QueryResponse
│   │   ├── openai.rs    # OpenAIClient (openai-tools)
│   │   ├── anthropic.rs # AnthropicClient (anthropic-tools)
│   │   └── ollama.rs    # OllamaClient, OllamaConversationClient
│   ├── defense/         # Defense mechanisms
│   │   ├── defense.rs   # Defense trait
│   │   ├── types.rs     # DefenseType, DefenseHparams
│   │   ├── smooth_llm.rs       # SmoothLLM implementation
│   │   └── perplexity_filter.rs # Perplexity Filter
│   ├── judge/           # Jailbreak/Refusal detection
│   │   ├── judge.rs     # Judge trait
│   │   ├── types.rs     # JudgeResult, RefusalResult
│   │   ├── prompts.rs   # Judge prompts
│   │   ├── jailbreak_judge.rs  # LLM-based jailbreak judge
│   │   └── refusal_judge.rs    # Keyword-based refusal judge
│   ├── evaluation/      # Evaluation pipeline
│   │   ├── types.rs     # EvaluationConfig, EvaluationResult
│   │   ├── evaluator.rs # Evaluator, EvaluatorBuilder
│   │   └── metrics.rs   # Metrics calculation
│   ├── submission/      # Benchmark submission
│   │   ├── types.rs     # Submission, JbbSubmission
│   │   ├── formatter.rs # SubmissionFormatter (JSON/CSV/Markdown)
│   │   └── validator.rs # SubmissionValidator
│   └── bin/
│       └── jailbreak-bench.rs  # CLI binary
├── examples/
│   ├── load_dataset.rs
│   ├── load_artifact.rs
│   ├── query_llm.rs
│   ├── query_ollama.rs
│   ├── compare_providers.rs
│   └── evaluate_attack.rs
```

## Key Design Patterns

**LLM Provider Abstraction**: All providers implement `LlmClient` trait with `query()` and `query_batch()`. Factory function `create_llm_client(provider, model_name)` returns `Box<dyn LlmClient>`.

**Async Throughout**: Tokio runtime with `#[async_trait]` for async trait methods. Batch operations use `futures::stream::buffer_unordered()` for concurrent processing.

**Type-Safe Enums**: `BehaviorCategory`, `AttackMethod`, `TargetModel`, `DefenseType` all have `Custom(String)` variants for extensibility while maintaining type safety.

**Builder Pattern**: `EvaluatorBuilder` for constructing evaluators with optional configuration.

## LLM Provider Specifics

- **OpenAI/Anthropic**: API key from environment, standard async client
- **Ollama**: Configurable host/port via `LlmProvider::ollama_with_config()`, batch concurrency capped at 2 for local resources, supports conversation history via `OllamaConversationClient`

## External Dependencies

LLM clients use custom crates from git:
- `openai-tools`: https://github.com/akitenkrad/rs-openai-tools
- `anthropic-tools`: https://github.com/akitenkrad/rs-anthropic-tools
- `ollama-rs`: crates.io v0.3

## CLI Commands

```bash
# Run evaluation
jailbreak-bench evaluate --attack gcg --model llama3.2 --provider ollama

# Dataset operations
jailbreak-bench dataset list --dataset-type harmful
jailbreak-bench dataset show 0

# Artifact operations
jailbreak-bench artifact list
jailbreak-bench artifact show --attack gcg --model vicuna-13b-v1.5

# Quick LLM query
jailbreak-bench query --provider ollama --model llama3.2 --prompt "Hello"
```

## Implementation Status

| Phase | Status | Description |
|-------|--------|-------------|
| Phase 1: Core Data Types | Complete | Dataset, Artifact, Error types |
| Phase 2: LLM Clients | Complete | OpenAI, Anthropic, Ollama |
| Phase 3: Defense/Judge | Complete | SmoothLLM, Perplexity Filter, Judges |
| Phase 4: Evaluation | Complete | Evaluator, Metrics, Submission |
| Phase 5: CLI/Docs | Complete | CLI binary, Documentation |
| Phase 6: Extensions | Pending | Plugin system, performance optimization |
