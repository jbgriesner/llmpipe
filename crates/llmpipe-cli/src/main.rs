use anyhow::Result;
use clap::Parser;
use tracing::{info, Level};
use tracing_subscriber::{fmt, EnvFilter};

mod args;
mod builder;
mod runner;

use args::{Cli, Commands, PluginsCommands};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    init_tracing(cli.verbose, cli.json_logs);

    match cli.command {
        Commands::Run { config, dry_run } => {
            let cfg = llmpipe_config::load_config(&config)?;
            info!(pipeline_id = %cfg.pipeline.id, "starting pipeline");

            if dry_run {
                println!("[dry-run] Pipeline '{}' validated — no data will be processed", cfg.pipeline.id);
            }

            let pipeline = builder::build_pipeline(&cfg)?;
            runner::run_pipeline(pipeline, dry_run).await?;
        }

        Commands::Validate { config } => {
            match llmpipe_config::load_config(&config) {
                Ok(cfg) => {
                    println!("✓ Config '{}' is valid (pipeline id: {})", config.display(), cfg.pipeline.id);
                }
                Err(e) => {
                    eprintln!("✗ Config validation failed: {}", e);
                    std::process::exit(1);
                }
            }
        }

        Commands::Plugins { command } => match command {
            PluginsCommands::List => {
                println!("No plugins installed. (WASM plugin support coming in Phase 8)");
            }
        },
    }

    Ok(())
}

fn init_tracing(verbose: u8, json: bool) {
    let level = match verbose {
        0 => Level::WARN,
        1 => Level::INFO,
        2 => Level::DEBUG,
        _ => Level::TRACE,
    };

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(level.to_string()));

    if json {
        tracing_subscriber::fmt()
            .json()
            .with_env_filter(filter)
            .init();
    } else {
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .init();
    }
}
