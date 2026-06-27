use anyhow::{bail, Result};
use async_trait::async_trait;
use camlock_core::device::{DeviceId, DeviceLockState, DeviceSnapshot};
use std::sync::Arc;
use tokio::sync::RwLock;

#[async_trait]
pub trait DeviceAdapter: Send + Sync {
    async fn list_devices(&self) -> Result<Vec<DeviceSnapshot>>;
    async fn apply_lock_state(
        &self,
        id: &DeviceId,
        lock: DeviceLockState,
    ) -> Result<DeviceSnapshot>;
}

pub struct DeviceService<A: DeviceAdapter> {
    adapter: Arc<A>,
}

impl<A: DeviceAdapter> DeviceService<A> {
    pub fn new(adapter: Arc<A>) -> Self {
        Self { adapter }
    }

    pub async fn list(&self) -> Result<Vec<DeviceSnapshot>> {
        self.adapter.list_devices().await
    }

    pub async fn apply_lock(&self, id: &DeviceId, lock: DeviceLockState) -> Result<DeviceSnapshot> {
        self.adapter.apply_lock_state(id, lock).await
    }
}

impl<A: DeviceAdapter> Clone for DeviceService<A> {
    fn clone(&self) -> Self {
        Self {
            adapter: Arc::clone(&self.adapter),
        }
    }
}

pub struct MockAdapter {
    devices: RwLock<Vec<DeviceSnapshot>>,
}

impl MockAdapter {
    pub fn new(devices: Vec<DeviceSnapshot>) -> Self {
        Self {
            devices: RwLock::new(devices),
        }
    }
}

#[async_trait]
impl DeviceAdapter for MockAdapter {
    async fn list_devices(&self) -> Result<Vec<DeviceSnapshot>> {
        Ok(self.devices.read().await.clone())
    }

    async fn apply_lock_state(
        &self,
        id: &DeviceId,
        lock: DeviceLockState,
    ) -> Result<DeviceSnapshot> {
        let mut guard = self.devices.write().await;
        if let Some(device) = guard.iter_mut().find(|d| &d.id == id) {
            device.lock_state = lock.clone();
            return Ok(device.clone());
        }
        bail!("device {} not found", id.0);
    }
}
