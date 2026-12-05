use aemulus_servers::{models::ModelIdentifier, serve_sim};
use clap::Parser;

#[derive(Parser)]
struct Cli {
    #[arg(short, long)]
    device_name: String,

    #[arg(short = 'i', long)]
    device_id: ModelIdentifier,

    #[arg(short, long)]
    port: u16,

    #[arg(short, long)]
    sim_url: String,

    #[arg(long)]
    server_url: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = tracing_subscriber::fmt::try_init();

    let cli = Cli::parse();

    serve_sim(
        cli.device_name,
        cli.device_id,
        cli.sim_url,
        cli.server_url,
        cli.port,
    )
    .await
}
