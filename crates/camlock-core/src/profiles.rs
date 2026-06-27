use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalibrationMatrix {
    pub matrix: [[f32; 3]; 3],
    pub offset: [f32; 3],
}

impl CalibrationMatrix {
    pub fn identity() -> Self {
        Self {
            matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            offset: [0.0, 0.0, 0.0],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalibrationProfile {
    pub id: String,
    pub device_id: String,
    pub display_name: String,
    pub created_at_unix: i64,
    pub matrix: CalibrationMatrix,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileSet {
    pub profiles: Vec<CalibrationProfile>,
}

impl Default for ProfileSet {
    fn default() -> Self {
        Self {
            profiles: Vec::new(),
        }
    }
}
