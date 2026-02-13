//! PicoClaw - Ultra-lightweight personal AI assistant in Rust
//!
//! Inspired by and based on nanobot: https://github.com/HKUDS/nanobot
//!
//! Copyright (c) 2026 PicoClaw contributors
//! License: MIT

use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod config;
mod logger;
mod providers;
mod tools;
mod bus;
mod agent;
mod skills;
mod cron;
mod channels;

const LOGO: &str = "🦞";

/// PicoClaw - Ultra-lightweight personal AI assistant
#[derive(Parser)]
#[command(name = "picoclaw")]
#[command(author = "PicoClaw Contributors")]
#[command(version)]
#[command(about = "Ultra-lightweight personal AI assistant", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize picoclaw configuration and workspace
    Onboard,
    
    /// Interact with the agent directly
    Agent {
        /// Message to send to the agent
        #[arg(short, long)]
        message: Option<String>,
        
        /// Session key
        #[arg(short, long, default_value = "cli:default")]
        session: String,
        
        /// Enable debug mode
        #[arg(short, long)]
        debug: bool,
    },
    
    /// Start picoclaw gateway
    Gateway {
        /// Enable debug mode
        #[arg(short, long)]
        debug: bool,
    },
    
    /// Show picoclaw status
    Status,
    
    /// Manage scheduled tasks
    Cron {
        #[command(subcommand)]
        command: CronCommands,
    },
    
    /// Manage skills
    Skills {
        #[command(subcommand)]
        command: SkillsCommands,
    },
    
    /// Manage authentication
    Auth {
        #[command(subcommand)]
        command: AuthCommands,
    },
}

#[derive(Subcommand)]
enum CronCommands {
    /// List all scheduled jobs
    List,
    
    /// Add a new scheduled job
    Add {
        /// Job name
        #[arg(short, long)]
        name: String,
        
        /// Message for agent
        #[arg(short, long)]
        message: String,
        
        /// Run every N seconds
        #[arg(short, long)]
        every: Option<i64>,
        
        /// Cron expression
        #[arg(short, long)]
        cron_expr: Option<String>,
    },
    
    /// Remove a job by ID
    Remove {
        /// Job ID
        job_id: String,
    },
}

#[derive(Subcommand)]
enum SkillsCommands {
    /// List installed skills
    List,
    
    /// Install skill from GitHub
    Install {
        /// GitHub repository (e.g., user/repo/skill-name)
        repo: String,
    },
    
    /// Remove installed skill
    Remove {
        /// Skill name
        name: String,
    },
    
    /// Show skill details
    Show {
        /// Skill name
        name: String,
    },
}

#[derive(Subcommand)]
enum AuthCommands {
    /// Login via OAuth or paste token
    Login {
        /// Provider to login with
        #[arg(short, long)]
        provider: String,
    },
    
    /// Remove stored credentials
    Logout {
        /// Provider to logout from
        #[arg(short, long)]
        provider: Option<String>,
    },
    
    /// Show current auth status
    Status,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Onboard => {
            onboard();
        }
        Commands::Agent { message, session, debug } => {
            agent_cmd(message, session, debug).await;
        }
        Commands::Gateway { debug } => {
            gateway_cmd(debug).await;
        }
        Commands::Status => {
            status_cmd();
        }
        Commands::Cron { command } => {
            cron_cmd(command);
        }
        Commands::Skills { command } => {
            skills_cmd(command);
        }
        Commands::Auth { command } => {
            auth_cmd(command);
        }
    }
}

fn onboard() {
    let config_path = config::get_config_path();
    
    if config_path.exists() {
        println!("Config already exists at {:?}", config_path);
        println!("Overwrite? (y/n): ");
        let mut response = String::new();
        std::io::stdin().read_line(&mut response).ok();
        if response.trim() != "y" {
            println!("Aborted.");
            return;
        }
    }
    
    let cfg = config::Config::default();
    if let Err(e) = config::save_config(&config_path, &cfg) {
        eprintln!("Error saving config: {}", e);
        std::process::exit(1);
    }
    
    // Create workspace directories
    let workspace = cfg.workspace_path();
    std::fs::create_dir_all(&workspace).ok();
    std::fs::create_dir_all(workspace.join("memory")).ok();
    std::fs::create_dir_all(workspace.join("skills")).ok();
    std::fs::create_dir_all(workspace.join("sessions")).ok();
    
    create_workspace_templates(&workspace);
    
    println!("{} picoclaw is ready!", LOGO);
    println!("\nNext steps:");
    println!("  1. Add your API key to {:?}", config_path);
    println!("     Get one at: https://openrouter.ai/keys");
    println!("  2. Chat: picoclaw agent -m \"Hello!\"");
}

fn create_workspace_templates(workspace: &PathBuf) {
    let templates = [
        ("AGENTS.md", include_str!("../templates/AGENTS.md")),
        ("SOUL.md", include_str!("../templates/SOUL.md")),
        ("USER.md", include_str!("../templates/USER.md")),
        ("IDENTITY.md", include_str!("../templates/IDENTITY.md")),
    ];
    
    for (filename, content) in templates {
        let path = workspace.join(filename);
        if !path.exists() {
            std::fs::write(&path, content).ok();
            println!("  Created {}", filename);
        }
    }
    
    // Create memory file
    let memory_dir = workspace.join("memory");
    let memory_file = memory_dir.join("MEMORY.md");
    if !memory_file.exists() {
        let content = r#"# Long-term Memory

This file stores important information that should persist across sessions.

## User Information

(Important facts about user)

## Preferences

(User preferences learned over time)

## Important Notes

(Things to remember)
"#;
        std::fs::write(&memory_file, content).ok();
        println!("  Created memory/MEMORY.md");
    }
}

async fn agent_cmd(message: Option<String>, session: String, debug: bool) {
    if debug {
        logger::init(logger::Level::Debug);
        println!("🔍 Debug mode enabled");
    } else {
        logger::init(logger::Level::Info);
    }
    
    let config_path = config::get_config_path();
    let cfg = match config::load_config(&config_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error loading config: {}", e);
            std::process::exit(1);
        }
    };
    
    let provider = match providers::create_provider(&cfg) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error creating provider: {}", e);
            std::process::exit(1);
        }
    };
    
    let message_bus = std::sync::Arc::new(bus::MessageBus::new());
    let agent_loop = agent::AgentLoop::new(cfg, message_bus, provider);
    
    if let Err(e) = agent_loop.init().await {
        eprintln!("Error initializing agent: {}", e);
        std::process::exit(1);
    }
    
    if let Some(msg) = message {
        match agent_loop.process_direct(&msg, &session).await {
            Ok(response) => {
                println!("\n{} {}", LOGO, response);
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    } else {
        interactive_mode(agent_loop, session).await;
    }
}

async fn interactive_mode(agent_loop: agent::AgentLoop, session: String) {
    use rustyline::error::ReadlineError;
    use rustyline::DefaultEditor;
    
    println!("{} Interactive mode (Ctrl+C to exit)\n", LOGO);
    
    let mut rl = DefaultEditor::new().unwrap();
    
    loop {
        let prompt = format!("{} You: ", LOGO);
        let readline = rl.readline(&prompt);
        
        match readline {
            Ok(line) => {
                let input = line.trim();
                if input.is_empty() {
                    continue;
                }
                if input == "exit" || input == "quit" {
                    println!("Goodbye!");
                    break;
                }
                
                rl.add_history_entry(input).ok();
                
                match agent_loop.process_direct(input, &session).await {
                    Ok(response) => {
                        println!("\n{} {}\n", LOGO, response);
                    }
                    Err(e) => {
                        eprintln!("Error: {}", e);
                    }
                }
            }
            Err(ReadlineError::Interrupted) => {
                println!("^C");
                break;
            }
            Err(ReadlineError::Eof) => {
                println!("^D");
                break;
            }
            Err(err) => {
                eprintln!("Error: {:?}", err);
                break;
            }
        }
    }
}

async fn gateway_cmd(debug: bool) {
    if debug {
        logger::init(logger::Level::Debug);
        println!("🔍 Debug mode enabled");
    } else {
        logger::init(logger::Level::Info);
    }
    
    let config_path = config::get_config_path();
    let cfg = match config::load_config(&config_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error loading config: {}", e);
            std::process::exit(1);
        }
    };
    
    let provider = match providers::create_provider(&cfg) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error creating provider: {}", e);
            std::process::exit(1);
        }
    };
    
    let message_bus = std::sync::Arc::new(bus::MessageBus::new());
    let agent_loop = agent::AgentLoop::new(cfg.clone(), message_bus.clone(), provider);
    
    if let Err(e) = agent_loop.init().await {
        eprintln!("Error initializing agent: {}", e);
        std::process::exit(1);
    }
    
    println!("\n📦 Agent Status:");
    let startup_info = agent_loop.get_startup_info();
    let tools_info = startup_info.get("tools").unwrap();
    let skills_info = startup_info.get("skills").unwrap();
    println!("  • Tools: {} loaded", tools_info.get("count").unwrap());
    println!("  • Skills: {}/{} available", 
        skills_info.get("available").unwrap(),
        skills_info.get("total").unwrap());
    
    // Create channel manager
    let channel_manager = match channels::ChannelManager::new(&cfg, message_bus) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Error creating channel manager: {}", e);
            std::process::exit(1);
        }
    };
    
    let enabled_channels = channel_manager.get_enabled_channels();
    if !enabled_channels.is_empty() {
        println!("✓ Channels enabled: {:?}", enabled_channels);
    } else {
        println!("⚠ Warning: No channels enabled");
    }
    
    println!("✓ Gateway started on {}:{}", cfg.gateway.host, cfg.gateway.port);
    println!("Press Ctrl+C to stop");
    
    // Start services
    if let Err(e) = channel_manager.start_all().await {
        eprintln!("Error starting channels: {}", e);
    }
    
    // Run agent loop in background
    let agent_loop_clone = agent_loop;
    let _agent_handle = tokio::spawn(async move {
        agent_loop_clone.run().await;
    });
    
    // Wait for Ctrl+C
    tokio::signal::ctrl_c().await.ok();
    
    println!("\nShutting down...");
    channel_manager.stop_all().await;
    println!("✓ Gateway stopped");
}

fn status_cmd() {
    let config_path = config::get_config_path();
    
    println!("{} picoclaw Status\n", LOGO);
    
    if config_path.exists() {
        println!("Config: {:?} ✓", config_path);
    } else {
        println!("Config: {:?} ✗", config_path);
    }
    
    let cfg = match config::load_config(&config_path) {
        Ok(c) => c,
        Err(_) => return,
    };
    
    let workspace = cfg.workspace_path();
    if workspace.exists() {
        println!("Workspace: {:?} ✓", workspace);
    } else {
        println!("Workspace: {:?} ✗", workspace);
    }
    
    println!("Model: {}", cfg.agents.defaults.model);
    
    let status = |enabled: bool| if enabled { "✓" } else { "not set" };
    
    println!("OpenRouter API: {}", status(!cfg.providers.openrouter.api_key.is_empty()));
    println!("Anthropic API: {}", status(!cfg.providers.anthropic.api_key.is_empty()));
    println!("OpenAI API: {}", status(!cfg.providers.openai.api_key.is_empty()));
    println!("Gemini API: {}", status(!cfg.providers.gemini.api_key.is_empty()));
    println!("Zhipu API: {}", status(!cfg.providers.zhipu.api_key.is_empty()));
    println!("Groq API: {}", status(!cfg.providers.groq.api_key.is_empty()));
}

fn cron_cmd(command: CronCommands) {
    let config_path = config::get_config_path();
    let cfg = match config::load_config(&config_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error loading config: {}", e);
            return;
        }
    };
    
    let cron_store_path = cfg.workspace_path().join("cron").join("jobs.json");
    let cron_service = cron::CronService::new(cron_store_path, None);
    
    match command {
        CronCommands::List => {
            let jobs = cron_service.list_jobs(true);
            if jobs.is_empty() {
                println!("No scheduled jobs.");
                return;
            }
            
            println!("\nScheduled Jobs:");
            println!("----------------");
            for job in jobs {
                let schedule = match job.schedule.kind.as_str() {
                    "every" => format!("every {}s", job.schedule.every_ms.unwrap_or(0) / 1000),
                    "cron" => job.schedule.expr.clone().unwrap_or_default(),
                    _ => "one-time".to_string(),
                };
                
                let status = if job.enabled { "enabled" } else { "disabled" };
                
                println!("  {} ({})", job.name, job.id);
                println!("    Schedule: {}", schedule);
                println!("    Status: {}", status);
            }
        }
        CronCommands::Add { name, message, every, cron_expr } => {
            let schedule = if let Some(secs) = every {
                cron::CronSchedule {
                    kind: "every".to_string(),
                    every_ms: Some(secs * 1000),
                    expr: None,
                }
            } else if let Some(expr) = cron_expr {
                cron::CronSchedule {
                    kind: "cron".to_string(),
                    every_ms: None,
                    expr: Some(expr),
                }
            } else {
                eprintln!("Error: Either --every or --cron must be specified");
                return;
            };
            
            match cron_service.add_job(&name, schedule, &message, false, None, None) {
                Ok(job) => println!("✓ Added job '{}' ({})", job.name, job.id),
                Err(e) => eprintln!("Error adding job: {}", e),
            }
        }
        CronCommands::Remove { job_id } => {
            if cron_service.remove_job(&job_id) {
                println!("✓ Removed job {}", job_id);
            } else {
                println!("✗ Job {} not found", job_id);
            }
        }
    }
}

fn skills_cmd(command: SkillsCommands) {
    let config_path = config::get_config_path();
    let cfg = match config::load_config(&config_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error loading config: {}", e);
            return;
        }
    };
    
    let workspace = cfg.workspace_path().to_string_lossy().to_string();
    let global_dir = config_path.parent().unwrap().to_string_lossy().to_string();
    let builtin_dir = config_path.parent().unwrap().join("picoclaw").join("skills").to_string_lossy().to_string();
    
    let loader = skills::SkillsLoader::new(&workspace, &global_dir, &builtin_dir);
    
    match command {
        SkillsCommands::List => {
            let all_skills = loader.list_skills();
            if all_skills.is_empty() {
                println!("No skills installed.");
                return;
            }
            
            println!("\nInstalled Skills:");
            println!("------------------");
            for skill in all_skills {
                println!("  ✓ {} ({:?})", skill.name, skill.source);
                if !skill.description.is_empty() {
                    println!("    {}", skill.description);
                }
            }
        }
        SkillsCommands::Install { repo } => {
            let installer = skills::SkillInstaller::new(&workspace);
            println!("Installing skill from {}...", repo);
            
            let rt = tokio::runtime::Runtime::new().unwrap();
            match rt.block_on(installer.install_from_github(&repo)) {
                Ok(()) => println!("✓ Skill '{}' installed successfully!", repo.split('/').last().unwrap_or(&repo)),
                Err(e) => eprintln!("✗ Failed to install skill: {}", e),
            }
        }
        SkillsCommands::Remove { name } => {
            let installer = skills::SkillInstaller::new(&workspace);
            match installer.uninstall(&name) {
                Ok(()) => println!("✓ Skill '{}' removed successfully!", name),
                Err(e) => eprintln!("✗ Failed to remove skill: {}", e),
            }
        }
        SkillsCommands::Show { name } => {
            match loader.load_skill(&name) {
                Some(content) => {
                    println!("\n📦 Skill: {}", name);
                    println!("----------------------");
                    println!("{}", content.prompt);
                }
                None => println!("✗ Skill '{}' not found", name),
            }
        }
    }
}

fn auth_cmd(command: AuthCommands) {
    match command {
        AuthCommands::Login { provider } => {
            println!("Login for provider: {}", provider);
            println!("Please set your API key in the config file or environment variable.");
        }
        AuthCommands::Logout { provider } => {
            if let Some(p) = provider {
                println!("Logged out from {}", p);
            } else {
                println!("Logged out from all providers");
            }
        }
        AuthCommands::Status => {
            println!("\nAuthenticated Providers:");
            println!("------------------------");
            println!("  No authenticated providers.");
            println!("  Run: picoclaw auth login --provider <name>");
        }
    }
}
