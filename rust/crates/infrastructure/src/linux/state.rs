//! The DNS values each NetworkManager profile had before the first change to it.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use dnsc_core::error::DnsError;
use serde::{Deserialize, Serialize};

use super::io_error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Previous {
    pub dns: String,
    pub ignore_v4: bool,
    pub ignore_v6: bool,
}

pub struct SavedProfiles {
    path: PathBuf,
}

impl SavedProfiles {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Does nothing for a profile already kept: its current values are ours.
    pub fn keep(&self, uuid: &str, previous: Previous) -> Result<(), DnsError> {
        let mut all = self.read()?;

        if all.contains_key(uuid) {
            return Ok(());
        }

        all.insert(uuid.into(), previous);
        self.write(&all)
    }

    pub fn get(&self, uuid: &str) -> Result<Option<Previous>, DnsError> {
        Ok(self.read()?.remove(uuid))
    }

    pub fn remove(&self, uuid: &str) -> Result<(), DnsError> {
        let mut all = self.read()?;

        if all.remove(uuid).is_some() {
            self.write(&all)?;
        }

        Ok(())
    }

    pub fn uuids(&self) -> Result<Vec<String>, DnsError> {
        Ok(self.read()?.into_keys().collect())
    }

    fn read(&self) -> Result<BTreeMap<String, Previous>, DnsError> {
        match fs::read_to_string(&self.path) {
            // A damaged file must not leave the user unable to disconnect.
            Ok(text) => Ok(serde_json::from_str(&text).unwrap_or_default()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(BTreeMap::new()),
            Err(error) => Err(io_error(error)),
        }
    }

    fn write(&self, all: &BTreeMap<String, Previous>) -> Result<(), DnsError> {
        let text = serde_json::to_string(all).map_err(|_| DnsError::Os(0))?;
        let temporary = self.path.with_extension("tmp");

        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder).map_err(io_error)?;
        }

        fs::write(&temporary, text).map_err(io_error)?;
        fs::rename(&temporary, &self.path).map_err(io_error)
    }
}
