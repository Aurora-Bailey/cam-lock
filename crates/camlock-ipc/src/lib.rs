pub mod proto {
    pub mod camlock {
        pub mod v1 {
            tonic::include_proto!("camlock.v1");
        }
    }
}

use anyhow::Result;
use camlock_core::device::{DeviceCapabilities, DeviceLockState, DeviceSnapshot};
use chrono::{TimeZone, Utc};
use proto::camlock::v1::{
    DeviceCapabilities as ProtoDeviceCapabilities, DeviceLockState as ProtoDeviceLockState,
    DeviceSnapshot as ProtoDeviceSnapshot,
};

pub fn snapshot_to_proto(snapshot: &DeviceSnapshot) -> ProtoDeviceSnapshot {
    ProtoDeviceSnapshot {
        id: snapshot.id.0.clone(),
        display_name: snapshot.display_name.0.clone(),
        connected: snapshot.connected,
        capabilities: Some(ProtoDeviceCapabilities {
            supports_focus_locked: snapshot.capabilities.supports_focus_locked,
            supports_lens_position: snapshot.capabilities.supports_lens_position,
            supports_white_balance_locked: snapshot.capabilities.supports_white_balance_locked,
            supports_temperature_tint: snapshot.capabilities.supports_temperature_tint,
            supports_white_balance_gains: snapshot.capabilities.supports_white_balance_gains,
            supports_exposure_custom: snapshot.capabilities.supports_exposure_custom,
            supports_iso: snapshot.capabilities.supports_iso,
        }),
        last_seen_unix: snapshot.last_seen.timestamp(),
        lock_state: Some(ProtoDeviceLockState {
            focus: snapshot.lock_state.focus,
            white_balance_temperature: snapshot.lock_state.white_balance_temperature,
            white_balance_tint: snapshot.lock_state.white_balance_tint,
            exposure_duration: snapshot.lock_state.exposure_duration,
            iso: snapshot.lock_state.iso,
        }),
        calibration_profile: snapshot.calibration_profile.clone(),
    }
}

pub fn proto_to_lock_state(proto: &ProtoDeviceLockState) -> DeviceLockState {
    DeviceLockState {
        focus: proto.focus,
        white_balance_temperature: proto.white_balance_temperature,
        white_balance_tint: proto.white_balance_tint,
        exposure_duration: proto.exposure_duration,
        iso: proto.iso,
    }
}

pub fn proto_to_capabilities(proto: &ProtoDeviceCapabilities) -> DeviceCapabilities {
    DeviceCapabilities {
        supports_focus_locked: proto.supports_focus_locked,
        supports_lens_position: proto.supports_lens_position,
        supports_white_balance_locked: proto.supports_white_balance_locked,
        supports_temperature_tint: proto.supports_temperature_tint,
        supports_white_balance_gains: proto.supports_white_balance_gains,
        supports_exposure_custom: proto.supports_exposure_custom,
        supports_iso: proto.supports_iso,
    }
}

pub fn proto_to_snapshot(proto: &ProtoDeviceSnapshot) -> Result<DeviceSnapshot> {
    let capabilities = proto
        .capabilities
        .as_ref()
        .map(proto_to_capabilities)
        .unwrap_or_default();
    let lock_state = proto
        .lock_state
        .as_ref()
        .map(proto_to_lock_state)
        .unwrap_or_default();
    Ok(DeviceSnapshot {
        id: camlock_core::device::DeviceId(proto.id.clone()),
        display_name: camlock_core::device::DeviceDisplayName(proto.display_name.clone()),
        connected: proto.connected,
        capabilities,
        last_seen: Utc
            .timestamp_opt(proto.last_seen_unix, 0)
            .single()
            .unwrap_or_else(Utc::now),
        lock_state,
        calibration_profile: proto.calibration_profile.clone(),
        metadata: Default::default(),
    })
}
