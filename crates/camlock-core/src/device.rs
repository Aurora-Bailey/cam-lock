use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeviceId(pub String);

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeviceDisplayName(pub String);

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeviceCapabilities {
    pub supports_focus_locked: bool,
    pub supports_lens_position: bool,
    pub supports_white_balance_locked: bool,
    pub supports_temperature_tint: bool,
    pub supports_white_balance_gains: bool,
    pub supports_exposure_custom: bool,
    pub supports_iso: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeviceLockState {
    pub focus: Option<f32>,
    pub white_balance_temperature: Option<f32>,
    pub white_balance_tint: Option<f32>,
    pub exposure_duration: Option<f32>,
    pub iso: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceSnapshot {
    pub id: DeviceId,
    pub display_name: DeviceDisplayName,
    pub connected: bool,
    pub capabilities: DeviceCapabilities,
    pub last_seen: DateTime<Utc>,
    pub lock_state: DeviceLockState,
    pub calibration_profile: Option<String>,
    pub metadata: BTreeMap<String, String>,
}

impl DeviceSnapshot {
    pub fn new(
        id: impl Into<String>,
        display_name: impl Into<String>,
        capabilities: DeviceCapabilities,
    ) -> Self {
        Self {
            id: DeviceId(id.into()),
            display_name: DeviceDisplayName(display_name.into()),
            connected: true,
            capabilities,
            last_seen: Utc::now(),
            lock_state: DeviceLockState::default(),
            calibration_profile: None,
            metadata: BTreeMap::new(),
        }
    }
}
