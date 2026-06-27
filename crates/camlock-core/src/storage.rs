use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};

pub struct CamlockPaths {
    base_dir: PathBuf,
}

impl CamlockPaths {
    pub fn new(base_dir: impl AsRef<Path>) -> Self {
        Self {
            base_dir: base_dir.as_ref().into(),
        }
    }

    pub fn platform_default() -> Result<Self> {
        let home = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("missing home directory"))?;
        Ok(Self::new(home.join("Library/Application Support/CamLock")))
    }

    pub fn ensure(&self) -> Result<()> {
        fs::create_dir_all(self.devices_dir())?;
        fs::create_dir_all(self.calibration_dir())?;
        Ok(())
    }

    pub fn devices_file(&self) -> PathBuf {
        self.base_dir.join("devices.json")
    }

    pub fn profiles_file(&self) -> PathBuf {
        self.base_dir.join("profiles.json")
    }

    pub fn calibration_dir(&self) -> PathBuf {
        self.base_dir.join("calibrations")
    }

    pub fn presets_file(&self) -> PathBuf {
        self.base_dir.join("presets.json")
    }

    pub fn devices_dir(&self) -> PathBuf {
        self.base_dir.clone()
    }
}
