use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use camlock_core::device::{DeviceCapabilities, DeviceId, DeviceSnapshot};
use camlock_device::{DeviceAdapter, DeviceService, MockAdapter};
use camlock_ipc::{
    proto::camlock::v1::{
        camlock_server::{Camlock, CamlockServer},
        ApplyPresetRequest, DeviceSettings, Empty, GetDeviceRequest, ListDevicesResponse,
        StreamingStatusResponse,
    },
    proto_to_lock_state, snapshot_to_proto,
};
use clap::Parser;
use tokio::net::UnixListener;
use tokio_stream::wrappers::UnixListenerStream;
use tonic::{transport::Server, Request, Response, Status};
use tracing::{error, info};

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, default_value = "/tmp/camlockd.sock")]
    socket: PathBuf,

    #[arg(long, default_value = "info")]
    log_level: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    tracing_subscriber::fmt()
        .with_env_filter(args.log_level)
        .init();

    if args.socket.exists() {
        std::fs::remove_file(&args.socket)?;
    }

    let sample_device = sample_snapshot();
    let adapter = Arc::new(MockAdapter::new(vec![sample_device]));
    let service = DeviceService::new(adapter);
    let grpc = CamlockGrpcService::new(service);

    let uds = UnixListener::bind(&args.socket)?;
    let incoming = UnixListenerStream::new(uds);

    info!(socket = %args.socket.display(), "camlockd listening");

    Server::builder()
        .add_service(CamlockServer::new(grpc))
        .serve_with_incoming(incoming)
        .await?;

    Ok(())
}

fn sample_snapshot() -> DeviceSnapshot {
    let mut caps = DeviceCapabilities::default();
    caps.supports_focus_locked = true;
    DeviceSnapshot::new("built-in", "Built-in Camera", caps)
}

struct CamlockGrpcService<A: DeviceAdapter + 'static> {
    devices: DeviceService<A>,
}

impl<A: DeviceAdapter + 'static> CamlockGrpcService<A> {
    fn new(devices: DeviceService<A>) -> Self {
        Self { devices }
    }
}

#[tonic::async_trait]
impl<A: DeviceAdapter + 'static> Camlock for CamlockGrpcService<A> {
    async fn list_devices(
        &self,
        _: Request<Empty>,
    ) -> Result<Response<ListDevicesResponse>, Status> {
        let devices = self
            .devices
            .list()
            .await
            .map_err(to_status)?
            .into_iter()
            .map(|d| snapshot_to_proto(&d))
            .collect();
        Ok(Response::new(ListDevicesResponse { devices }))
    }

    async fn get_device_capabilities(
        &self,
        request: Request<GetDeviceRequest>,
    ) -> Result<Response<camlock_ipc::proto::camlock::v1::DeviceSnapshot>, Status> {
        let req = request.into_inner();
        let devices = self.devices.list().await.map_err(to_status)?;
        let snapshot = devices
            .into_iter()
            .find(|d| d.id.0 == req.id)
            .ok_or_else(|| Status::not_found("device not found"))?;
        Ok(Response::new(snapshot_to_proto(&snapshot)))
    }

    async fn set_device_settings(
        &self,
        request: Request<DeviceSettings>,
    ) -> Result<Response<camlock_ipc::proto::camlock::v1::DeviceSnapshot>, Status> {
        let req = request.into_inner();
        let lock_state = req
            .lock_state
            .as_ref()
            .map(proto_to_lock_state)
            .ok_or_else(|| Status::invalid_argument("missing lock state"))?;
        let snapshot = self
            .devices
            .apply_lock(&DeviceId(req.device_id.clone()), lock_state)
            .await
            .map_err(to_status)?;
        Ok(Response::new(snapshot_to_proto(&snapshot)))
    }

    async fn set_calibration_profile(
        &self,
        _request: Request<DeviceSettings>,
    ) -> Result<Response<camlock_ipc::proto::camlock::v1::DeviceSnapshot>, Status> {
        Err(Status::unimplemented("calibration updates not wired yet"))
    }

    async fn clear_calibration(
        &self,
        _request: Request<GetDeviceRequest>,
    ) -> Result<Response<camlock_ipc::proto::camlock::v1::DeviceSnapshot>, Status> {
        Err(Status::unimplemented("calibration clearing not wired yet"))
    }

    async fn apply_preset_to_all(
        &self,
        _request: Request<ApplyPresetRequest>,
    ) -> Result<Response<Empty>, Status> {
        Err(Status::unimplemented("presets not wired yet"))
    }

    async fn get_streaming_status(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<StreamingStatusResponse>, Status> {
        Ok(Response::new(StreamingStatusResponse {
            client_counts: Default::default(),
        }))
    }
}

fn to_status(err: anyhow::Error) -> Status {
    error!(error = %err, "camlockd error");
    Status::internal(err.to_string())
}
