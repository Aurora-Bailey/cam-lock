use anyhow::{bail, Result};
use camlock_core::profiles::{CalibrationMatrix, CalibrationProfile};
use serde::{Deserialize, Serialize};
use std::time::SystemTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameDimensions {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartDetection {
    pub patch_rgba: Vec<[f32; 4]>,
    pub dimensions: FrameDimensions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalibrationRequest {
    pub device_id: String,
    pub display_name: String,
    pub frame: Vec<u8>,
    pub dimensions: FrameDimensions,
}

pub fn detect_chart(_req: &CalibrationRequest) -> Result<ChartDetection> {
    bail!("chart detection not implemented yet")
}

pub fn solve_profile(
    req: &CalibrationRequest,
    detection: &ChartDetection,
) -> Result<CalibrationProfile> {
    if detection.patch_rgba.is_empty() {
        bail!("no chart patches to solve");
    }

    let created_at_unix = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)?
        .as_secs() as i64;

    Ok(CalibrationProfile {
        id: format!("{}-{}", req.device_id, created_at_unix),
        device_id: req.device_id.clone(),
        display_name: format!("{} CCM", req.display_name),
        created_at_unix,
        matrix: CalibrationMatrix::identity(),
        description: Some("placeholder identity CCM".into()),
    })
}
