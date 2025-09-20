use clap::{Parser, Subcommand};
use anyhow::Result;

#[derive(Parser, Debug)]
#[command(name = "zerotrust")] 
#[command(about = "Zero-Trust Neural Inference (MPC)")] 
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    Keygen {
        #[arg(long)]
        output: String,
    },
    Infer {
        #[arg(long)]
        model: String,
        #[arg(long)]
        prompt: String,
        #[arg(long, default_value_t = 5)]
        providers: usize,
        #[arg(long, default_value_t = 3)]
        threshold: usize,
    },
    ProviderStart {
        #[arg(long)]
        stake: u64,
        #[arg(long, default_value = "A100")]
        gpu_type: String,
        #[arg(long, default_value = "us-west")]
        region: String,
    },
}

pub async fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Commands::Keygen { output } => {
            crate::network::keys::generate_and_write(&output)?;
        }
        Commands::Infer { model, prompt, providers, threshold } => {
            crate::inference::runner::run_inference(model, prompt, providers, threshold).await?;
        }
        Commands::ProviderStart { stake, gpu_type: _, region: _ } => {
            crate::network::provider::start_provider(stake).await?;
        }
    }
    Ok(())
}


