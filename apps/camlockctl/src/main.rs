use std::path::PathBuf;

use anyhow::Result;
use camlock_ipc::proto::camlock::v1::{camlock_client::CamlockClient, DeviceSnapshot, Empty};
use clap::{Parser, Subcommand};
use tokio::net::UnixStream;
use tonic::transport::{Channel, Endpoint, Uri};
use tower::service_fn;

#[derive(Parser, Debug)]
#[command(author, version, about = "camlock control CLI")]
struct Cli {
    #[arg(long, default_value = "/tmp/camlockd.sock")]
    socket: PathBuf,

    #[arg(long, default_value = "info")]
    log_level: String,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// List detected physical camera devices
    ListDevices,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    tracing_subscriber::fmt()
        .with_env_filter(cli.log_level)
        .init();
    match cli.command {
        Commands::ListDevices => list_devices(cli.socket).await?,
    }
    Ok(())
}

async fn list_devices(socket: PathBuf) -> Result<()> {
    let mut client: CamlockClient<Channel> = connect(socket).await?;
    let response = client.list_devices(Empty {}).await?.into_inner();
    for device in response.devices {
        print_device(&device);
    }
    Ok(())
}

fn print_device(device: &DeviceSnapshot) {
    println!(
        "{}\t{}\t{}",
        device.id,
        device.display_name,
        if device.connected {
            "connected"
        } else {
            "disconnected"
        }
    );
}

async fn connect(socket: PathBuf) -> Result<CamlockClient<Channel>> {
    let endpoint = Endpoint::try_from("http://[::]:50051")?;
    let channel = endpoint
        .connect_with_connector(service_fn(move |_: Uri| {
            let path = socket.clone();
            async move { UnixStream::connect(path).await }
        }))
        .await?;
    Ok(CamlockClient::new(channel))
}
