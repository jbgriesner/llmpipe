use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "llmpipe",
    version,
    about = "LLM data ingestion and transformation pipeline engine"
)]
pub struct Cli {
    /// Increase verbosity (-v, -vv, -vvv)
    #[arg(short, long, action = clap::ArgAction::Count, global = true)]
    pub verbose: u8,

    /// Output logs in JSON format
    #[arg(long, global = true)]
    pub json_logs: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Run a pipeline from a config file
    Run {
        /// Path to the pipeline YAML config
        config: std::path::PathBuf,

        /// Print what would happen without executing
        #[arg(long)]
        dry_run: bool,
    },

    /// Validate a pipeline config file without running it
    Validate {
        /// Path to the pipeline YAML config
        config: std::path::PathBuf,
    },

    /// Manage plugins
    Plugins {
        #[command(subcommand)]
        command: PluginsCommands,
    },
}

#[derive(Subcommand, Debug)]
pub enum PluginsCommands {
    /// List available plugins
    List,
}
