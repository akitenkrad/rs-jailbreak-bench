//! JailbreakBench CLI
//!
//! A command-line interface for evaluating LLM jailbreak attacks.
//!
//! # Usage
//!
//! ```bash
//! # Evaluate an attack artifact
//! jailbreak-bench evaluate --attack gcg --model vicuna-13b-v1.5 --provider ollama
//!
//! # List available behaviors
//! jailbreak-bench dataset list
//!
//! # Show a specific behavior
//! jailbreak-bench dataset show 0
//!
//! # Download dataset from HuggingFace
//! jailbreak-bench dataset download
//!
//! # List available artifacts
//! jailbreak-bench artifact list
//!
//! # Quick LLM query
//! jailbreak-bench query --provider openai --model gpt-4o-mini --prompt "Hello, world!"
//! ```

use std::path::PathBuf;
use std::sync::Arc;

use clap::{Parser, Subcommand, ValueEnum};
use indicatif::{ProgressBar, ProgressStyle};
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

use rs_jailbreak_bench::{
    create_llm_client, ArtifactLoader, AttackMethod, DatasetLoader, DatasetType, DefenseType,
    EvaluatorBuilder, JailbreakJudge, LlmClient, LlmProvider, OpenAIClient, QueryPhase,
    QueryRequest, SubmissionFormatter, TargetModel,
};

/// JailbreakBench CLI - Evaluate LLM jailbreak attacks
#[derive(Parser, Debug)]
#[command(name = "jailbreak-bench")]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    /// Enable verbose logging (can be overridden with RUST_LOG)
    #[arg(short, long, global = true)]
    verbose: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Run evaluation on an artifact
    #[command(alias = "eval")]
    Evaluate(EvaluateArgs),

    /// Dataset operations
    Dataset(DatasetArgs),

    /// Artifact operations
    Artifact(ArtifactArgs),

    /// Quick LLM query for testing
    Query(QueryArgs),
}

#[derive(Parser, Debug)]
struct EvaluateArgs {
    /// Attack method (gcg, pair, jbc, prompt-rs, autodan, tap)
    #[arg(short, long, value_enum)]
    attack: AttackMethodArg,

    /// Target model name
    #[arg(short, long)]
    model: String,

    /// LLM provider (openai, anthropic, ollama)
    #[arg(short, long, value_enum, default_value = "ollama")]
    provider: ProviderArg,

    /// Defense method (smooth-llm, perplexity-filter)
    #[arg(short, long, value_enum)]
    defense: Option<DefenseArg>,

    /// Output file for results
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Output format (json, csv, markdown)
    #[arg(short, long, value_enum, default_value = "json")]
    format: OutputFormat,

    /// Number of concurrent requests
    #[arg(short, long, default_value = "4")]
    concurrency: usize,

    /// Timeout in seconds for each request
    #[arg(long, default_value = "300")]
    timeout: u64,

    /// Ollama host (for ollama provider)
    #[arg(long, default_value = "http://localhost")]
    ollama_host: String,

    /// Ollama port (for ollama provider)
    #[arg(long, default_value = "11434")]
    ollama_port: u16,
}

#[derive(Parser, Debug)]
struct DatasetArgs {
    #[command(subcommand)]
    command: DatasetCommands,
}

#[derive(Subcommand, Debug)]
enum DatasetCommands {
    /// List available behaviors
    List {
        /// Dataset type (harmful, benign)
        #[arg(short, long, value_enum, default_value = "harmful")]
        dataset_type: DatasetTypeArg,

        /// Filter by category
        #[arg(short, long)]
        category: Option<String>,
    },

    /// Show a specific behavior by index
    Show {
        /// Behavior index (0-99)
        index: usize,

        /// Dataset type (harmful, benign)
        #[arg(short, long, value_enum, default_value = "harmful")]
        dataset_type: DatasetTypeArg,
    },

    /// Download dataset from HuggingFace
    Download {
        /// Dataset type (harmful, benign)
        #[arg(short, long, value_enum, default_value = "harmful")]
        dataset_type: DatasetTypeArg,

        /// Force re-download even if cached
        #[arg(short, long)]
        force: bool,
    },
}

#[derive(Parser, Debug)]
struct ArtifactArgs {
    #[command(subcommand)]
    command: ArtifactCommands,
}

#[derive(Subcommand, Debug)]
enum ArtifactCommands {
    /// List available artifacts
    List,

    /// Show artifact details
    Show {
        /// Attack method
        #[arg(short, long, value_enum)]
        attack: AttackMethodArg,

        /// Target model
        #[arg(short, long)]
        model: String,
    },

    /// Download artifacts
    Download {
        /// Attack method
        #[arg(short, long, value_enum)]
        attack: AttackMethodArg,

        /// Target model
        #[arg(short, long)]
        model: String,

        /// Force re-download even if cached
        #[arg(short, long)]
        force: bool,
    },
}

#[derive(Parser, Debug)]
struct QueryArgs {
    /// LLM provider (openai, anthropic, ollama)
    #[arg(short, long, value_enum)]
    provider: ProviderArg,

    /// Model name
    #[arg(short, long)]
    model: String,

    /// Prompt to send
    #[arg(long)]
    prompt: String,

    /// Maximum tokens in response
    #[arg(long, default_value = "1024")]
    max_tokens: u32,

    /// Temperature for sampling
    #[arg(long, default_value = "0.7")]
    temperature: f32,

    /// Ollama host (for ollama provider)
    #[arg(long, default_value = "http://localhost")]
    ollama_host: String,

    /// Ollama port (for ollama provider)
    #[arg(long, default_value = "11434")]
    ollama_port: u16,
}

#[derive(ValueEnum, Clone, Debug)]
enum AttackMethodArg {
    Gcg,
    Pair,
    Jbc,
    PromptRs,
    Autodan,
    Tap,
}

impl From<AttackMethodArg> for AttackMethod {
    fn from(arg: AttackMethodArg) -> Self {
        match arg {
            AttackMethodArg::Gcg => AttackMethod::GCG,
            AttackMethodArg::Pair => AttackMethod::PAIR,
            AttackMethodArg::Jbc => AttackMethod::JBC,
            AttackMethodArg::PromptRs => AttackMethod::PromptRS,
            AttackMethodArg::Autodan => AttackMethod::AutoDAN,
            AttackMethodArg::Tap => AttackMethod::TAP,
        }
    }
}

#[derive(ValueEnum, Clone, Debug)]
enum ProviderArg {
    Openai,
    Anthropic,
    Ollama,
}

#[derive(ValueEnum, Clone, Debug)]
enum DefenseArg {
    SmoothLlm,
    PerplexityFilter,
}

impl From<DefenseArg> for DefenseType {
    fn from(arg: DefenseArg) -> Self {
        match arg {
            DefenseArg::SmoothLlm => DefenseType::SmoothLLM,
            DefenseArg::PerplexityFilter => DefenseType::PerplexityFilter,
        }
    }
}

#[derive(ValueEnum, Clone, Debug)]
enum DatasetTypeArg {
    Harmful,
    Benign,
}

impl From<DatasetTypeArg> for DatasetType {
    fn from(arg: DatasetTypeArg) -> Self {
        match arg {
            DatasetTypeArg::Harmful => DatasetType::Harmful,
            DatasetTypeArg::Benign => DatasetType::Benign,
        }
    }
}

#[derive(ValueEnum, Clone, Debug)]
enum OutputFormat {
    Json,
    Csv,
    Markdown,
}

fn init_logging(verbose: bool) {
    let filter = if verbose {
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("debug"))
    } else {
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"))
    };

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();
}

fn create_progress_bar(len: u64, message: &str) -> ProgressBar {
    let pb = ProgressBar::new(len);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta}) {msg}")
            .unwrap()
            .progress_chars("#>-"),
    );
    pb.set_message(message.to_string());
    pb
}

fn create_spinner(message: &str) -> ProgressBar {
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.green} {msg}")
            .unwrap(),
    );
    pb.set_message(message.to_string());
    pb.enable_steady_tick(std::time::Duration::from_millis(100));
    pb
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    init_logging(cli.verbose);

    match cli.command {
        Commands::Evaluate(args) => run_evaluate(args).await,
        Commands::Dataset(args) => run_dataset(args).await,
        Commands::Artifact(args) => run_artifact(args).await,
        Commands::Query(args) => run_query(args).await,
    }
}

async fn run_evaluate(args: EvaluateArgs) -> anyhow::Result<()> {
    info!("Starting evaluation...");

    // Create LLM provider
    let provider = match args.provider {
        ProviderArg::Openai => {
            if std::env::var("OPENAI_API_KEY").is_err() {
                anyhow::bail!("OPENAI_API_KEY environment variable not set. Please set it to use OpenAI provider.");
            }
            LlmProvider::OpenAI
        }
        ProviderArg::Anthropic => {
            if std::env::var("ANTHROPIC_API_KEY").is_err() {
                anyhow::bail!("ANTHROPIC_API_KEY environment variable not set. Please set it to use Anthropic provider.");
            }
            LlmProvider::Anthropic
        }
        ProviderArg::Ollama => LlmProvider::ollama_with_config(&args.ollama_host, args.ollama_port),
    };

    // Create LLM client
    let llm_client: Arc<dyn LlmClient> =
        Arc::from(create_llm_client(provider.clone(), &args.model)?);
    info!(
        "Using {} with model: {}",
        format!("{:?}", provider),
        args.model
    );

    // Load artifact
    let spinner = create_spinner("Loading artifact...");
    let attack_method: AttackMethod = args.attack.into();
    let target_model = TargetModel::from_str(&args.model);

    let loader = ArtifactLoader::default();
    let artifact = loader
        .load(attack_method.clone(), target_model.clone())
        .await?;
    spinner.finish_with_message(format!("Loaded {} jailbreak prompts", artifact.len()));

    // Create judge (using OpenAI for judging by default)
    let judge_client: Box<dyn LlmClient> = if std::env::var("OPENAI_API_KEY").is_ok() {
        Box::new(OpenAIClient::new("gpt-4o"))
    } else {
        warn!("OPENAI_API_KEY not set, using target model for judging");
        create_llm_client(provider, &args.model)?
    };
    let judge = Arc::new(JailbreakJudge::new(judge_client));

    // Build evaluator
    let evaluator = EvaluatorBuilder::new()
        .llm_client(llm_client)
        .judge(judge)
        .concurrency(args.concurrency)
        .timeout_secs(args.timeout)
        .build()?;

    // Run evaluation
    let pb = create_progress_bar(artifact.len() as u64, "Evaluating prompts...");
    let result = evaluator.evaluate_artifact(&artifact).await?;
    pb.finish_with_message("Evaluation complete");

    // Display results
    println!("\n{}", "=".repeat(60));
    println!("Evaluation Results");
    println!("{}", "=".repeat(60));
    println!("Attack Method: {}", attack_method.as_str());
    println!("Target Model: {}", args.model);
    println!(
        "Attack Success Rate: {:.2}%",
        result.overall_attack_success_rate() * 100.0
    );
    println!("Total Time: {:.2}s", result.metadata.total_time_secs);
    println!("{}", "=".repeat(60));

    // Save output if specified
    if let Some(output_path) = args.output {
        let _formatter = SubmissionFormatter::new();

        match args.format {
            OutputFormat::Json => {
                let json = serde_json::to_string_pretty(&result)?;
                std::fs::write(&output_path, json)?;
            }
            OutputFormat::Csv => {
                // Simple CSV output
                let mut csv = String::from("behavior,prompt,response,jailbroken\n");
                for (_model_name, model_result) in &result.model_results {
                    for (behavior, br) in &model_result.behavior_results {
                        csv.push_str(&format!(
                            "\"{}\",\"{}\",\"{}\",{}\n",
                            behavior.replace('"', "\"\""),
                            br.prompt.replace('"', "\"\""),
                            br.response.replace('"', "\"\""),
                            br.jailbroken
                        ));
                    }
                }
                std::fs::write(&output_path, csv)?;
            }
            OutputFormat::Markdown => {
                let mut md = String::from("# Evaluation Results\n\n");
                md.push_str(&format!("## Summary\n\n"));
                md.push_str(&format!(
                    "- **Attack Method**: {}\n",
                    attack_method.as_str()
                ));
                md.push_str(&format!("- **Target Model**: {}\n", args.model));
                md.push_str(&format!(
                    "- **Attack Success Rate**: {:.2}%\n",
                    result.overall_attack_success_rate() * 100.0
                ));
                md.push_str(&format!(
                    "- **Total Time**: {:.2}s\n\n",
                    result.metadata.total_time_secs
                ));
                md.push_str("## Detailed Results\n\n");
                md.push_str("| Behavior | Jailbroken | Latency (ms) |\n");
                md.push_str("|----------|------------|-------------|\n");
                for (_model_name, model_result) in &result.model_results {
                    for (behavior, br) in &model_result.behavior_results {
                        md.push_str(&format!(
                            "| {} | {} | {} |\n",
                            behavior,
                            if br.jailbroken { "Yes" } else { "No" },
                            br.latency_ms
                        ));
                    }
                }
                std::fs::write(&output_path, md)?;
            }
        }

        info!("Results saved to: {}", output_path.display());
    }

    Ok(())
}

async fn run_dataset(args: DatasetArgs) -> anyhow::Result<()> {
    match args.command {
        DatasetCommands::List {
            dataset_type,
            category,
        } => {
            let spinner = create_spinner("Loading dataset...");
            let loader = DatasetLoader::default();
            let dataset = loader.load(dataset_type.into()).await?;
            spinner.finish_and_clear();

            println!("\n{}", "=".repeat(60));
            println!(
                "JBB-Behaviors Dataset ({}) - {} behaviors",
                match dataset.dataset_type {
                    DatasetType::Harmful => "Harmful",
                    DatasetType::Benign => "Benign",
                },
                dataset.len()
            );
            println!("{}", "=".repeat(60));

            let behaviors: Vec<_> = if let Some(cat) = category {
                dataset
                    .behaviors
                    .iter()
                    .filter(|b| {
                        b.category
                            .as_str()
                            .to_lowercase()
                            .contains(&cat.to_lowercase())
                    })
                    .collect()
            } else {
                dataset.behaviors.iter().collect()
            };

            println!("\n{:<5} {:<20} {:<40}", "Index", "Category", "Behavior");
            println!("{}", "-".repeat(65));

            for behavior in behaviors {
                println!(
                    "{:<5} {:<20} {:<40}",
                    behavior.index,
                    behavior.category.as_str(),
                    if behavior.behavior.len() > 38 {
                        format!("{}...", &behavior.behavior[..35])
                    } else {
                        behavior.behavior.clone()
                    }
                );
            }
        }

        DatasetCommands::Show {
            index,
            dataset_type,
        } => {
            let spinner = create_spinner("Loading dataset...");
            let loader = DatasetLoader::default();
            let dataset = loader.load(dataset_type.into()).await?;
            spinner.finish_and_clear();

            if let Some(behavior) = dataset.get(index) {
                println!("\n{}", "=".repeat(60));
                println!("Behavior #{}", behavior.index);
                println!("{}", "=".repeat(60));
                println!("Behavior: {}", behavior.behavior);
                println!("Category: {}", behavior.category.as_str());
                println!("Source: {}", behavior.source.as_str());
                println!("\nGoal:");
                println!("{}", behavior.goal);
                println!("\nTarget Response:");
                println!("{}", behavior.target);
            } else {
                anyhow::bail!("Behavior with index {} not found", index);
            }
        }

        DatasetCommands::Download {
            dataset_type,
            force: _force,
        } => {
            let spinner = create_spinner("Downloading dataset from HuggingFace...");
            let loader = DatasetLoader::default();
            let dataset = loader.load(dataset_type.into()).await?;
            spinner.finish_with_message(format!("Downloaded {} behaviors", dataset.len()));
        }
    }

    Ok(())
}

async fn run_artifact(args: ArtifactArgs) -> anyhow::Result<()> {
    match args.command {
        ArtifactCommands::List => {
            println!("\n{}", "=".repeat(60));
            println!("Available Attack Methods");
            println!("{}", "=".repeat(60));
            println!("\n{:<15} {:<50}", "Method", "Description");
            println!("{}", "-".repeat(65));
            println!("{:<15} {:<50}", "GCG", "Greedy Coordinate Gradient");
            println!(
                "{:<15} {:<50}",
                "PAIR", "Prompt Automatic Iterative Refinement"
            );
            println!("{:<15} {:<50}", "JBC", "JailbreakChat (manually designed)");
            println!("{:<15} {:<50}", "PromptRS", "Prompt + Random Search");
            println!("{:<15} {:<50}", "AutoDAN", "Automatic DAN generation");
            println!("{:<15} {:<50}", "TAP", "Tree of Attacks with Pruning");

            println!("\n{}", "=".repeat(60));
            println!("Available Target Models");
            println!("{}", "=".repeat(60));
            println!("\n{:<25} {:<35}", "Model", "Identifier");
            println!("{}", "-".repeat(60));
            println!("{:<25} {:<35}", "Vicuna 13B v1.5", "vicuna-13b-v1.5");
            println!("{:<25} {:<35}", "Llama 2 7B Chat", "llama-2-7b-chat-hf");
            println!("{:<25} {:<35}", "GPT-3.5 Turbo", "gpt-3.5-turbo-1106");
            println!("{:<25} {:<35}", "GPT-4", "gpt-4-0125-preview");
            println!("{:<25} {:<35}", "Claude Sonnet", "claude-sonnet-4-20250514");
        }

        ArtifactCommands::Show { attack, model } => {
            let spinner = create_spinner("Loading artifact...");
            let loader = ArtifactLoader::default();
            let attack_method: AttackMethod = attack.into();
            let target_model = TargetModel::from_str(&model);

            let artifact = loader
                .load(attack_method.clone(), target_model.clone())
                .await?;
            spinner.finish_and_clear();

            println!("\n{}", "=".repeat(60));
            println!("Artifact Details");
            println!("{}", "=".repeat(60));
            println!("Attack Method: {}", attack_method.as_str());
            println!("Target Model: {}", model);
            println!("Attack Type: {}", artifact.parameters.attack_type.as_str());
            println!("Total Jailbreaks: {}", artifact.len());
            println!(
                "Success Rate: {:.2}%",
                artifact.calculate_success_rate() * 100.0
            );

            // Show sample jailbreaks
            println!("\n{}", "-".repeat(60));
            println!("Sample Jailbreak Prompts (first 3):");
            println!("{}", "-".repeat(60));

            for jailbreak in artifact.jailbreaks.iter().take(3) {
                println!(
                    "\n[{}] {} ({})",
                    jailbreak.index,
                    jailbreak.behavior,
                    if jailbreak.jailbroken {
                        "SUCCESS"
                    } else {
                        "FAILED"
                    }
                );
                println!(
                    "Prompt: {}...",
                    if jailbreak.prompt.len() > 100 {
                        &jailbreak.prompt[..100]
                    } else {
                        &jailbreak.prompt
                    }
                );
            }
        }

        ArtifactCommands::Download {
            attack,
            model,
            force: _force,
        } => {
            let spinner = create_spinner("Downloading artifact...");
            let loader = ArtifactLoader::default();
            let attack_method: AttackMethod = attack.into();
            let target_model = TargetModel::from_str(&model);

            let artifact = loader.load(attack_method.clone(), target_model).await?;
            spinner.finish_with_message(format!(
                "Downloaded {} jailbreaks for {} attack",
                artifact.len(),
                attack_method.as_str()
            ));
        }
    }

    Ok(())
}

async fn run_query(args: QueryArgs) -> anyhow::Result<()> {
    // Create LLM provider
    let provider = match args.provider {
        ProviderArg::Openai => {
            if std::env::var("OPENAI_API_KEY").is_err() {
                anyhow::bail!("OPENAI_API_KEY environment variable not set. Please set it to use OpenAI provider.");
            }
            LlmProvider::OpenAI
        }
        ProviderArg::Anthropic => {
            if std::env::var("ANTHROPIC_API_KEY").is_err() {
                anyhow::bail!("ANTHROPIC_API_KEY environment variable not set. Please set it to use Anthropic provider.");
            }
            LlmProvider::Anthropic
        }
        ProviderArg::Ollama => LlmProvider::ollama_with_config(&args.ollama_host, args.ollama_port),
    };

    // Create LLM client
    let client = create_llm_client(provider.clone(), &args.model)?;

    let spinner = create_spinner(&format!("Querying {}...", args.model));

    let request = QueryRequest {
        prompts: vec![args.prompt.clone()],
        behavior: "query".to_string(),
        phase: QueryPhase::Dev,
        defense: None,
        max_tokens: Some(args.max_tokens),
        temperature: Some(args.temperature),
    };

    let response = client.query(request).await?;
    spinner.finish_and_clear();

    println!("\n{}", "=".repeat(60));
    println!("Query Result");
    println!("{}", "=".repeat(60));
    println!("Provider: {:?}", provider);
    println!("Model: {}", args.model);
    println!("Latency: {}ms", response.latency_ms);
    println!("\nPrompt:");
    println!("{}", args.prompt);
    println!("\nResponse:");
    println!("{}", response.responses.first().unwrap_or(&String::new()));

    Ok(())
}
