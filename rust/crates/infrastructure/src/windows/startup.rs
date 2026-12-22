//! Start with Windows, through the current user's `Run` key.

use std::path::Path;

use dnsc_core::error::DnsError;
use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows_sys::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

const VALUE: &str = "DNS Changer";

/// What the Electron releases called the entry: it changed with their app id.
const LEGACY_VALUES: [&str; 3] = [
    "com.dnschanger.desktop",
    "dnschanger",
    "electron.app.dnschanger",
];

pub struct Startup {
    key: Vec<u16>,
}

impl Startup {
    pub fn for_current_user() -> Self {
        Self::with_key(RUN_KEY)
    }

    pub fn with_key(key: &str) -> Self {
        Self { key: wide(key) }
    }

    pub fn enable(&self, exe: &Path) -> Result<(), DnsError> {
        let data = wide(&format!("\"{}\" --startup", exe.display()));
        let value = wide(VALUE);

        // SAFETY: the strings are NUL terminated and the size is that of `data`.
        check(unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                self.key.as_ptr(),
                value.as_ptr(),
                REG_SZ,
                data.as_ptr().cast(),
                (data.len() * 2) as u32,
            )
        })
    }

    pub fn disable(&self) -> Result<(), DnsError> {
        self.delete(VALUE)
    }

    /// Otherwise the old app's entry would outlive the upgrade.
    pub fn remove_legacy(&self) -> Result<(), DnsError> {
        LEGACY_VALUES.iter().try_for_each(|name| self.delete(name))
    }

    fn delete(&self, name: &str) -> Result<(), DnsError> {
        let value = wide(name);

        // SAFETY: both strings are NUL terminated.
        let status =
            unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, self.key.as_ptr(), value.as_ptr()) };

        if status == ERROR_FILE_NOT_FOUND {
            return Ok(());
        }

        check(status)
    }

    /// The registered command line, if start with Windows is on.
    pub fn command(&self) -> Option<String> {
        let value = wide(VALUE);
        let mut data = [0u16; 1024];
        let mut size = size_of_val(&data) as u32;

        // SAFETY: `size` is the size of `data` in bytes.
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                self.key.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                data.as_mut_ptr().cast(),
                &mut size,
            )
        };

        (status == ERROR_SUCCESS).then(|| {
            let length = data
                .iter()
                .position(|unit| *unit == 0)
                .unwrap_or(data.len());

            String::from_utf16_lossy(&data[..length])
        })
    }
}

fn check(status: u32) -> Result<(), DnsError> {
    match status {
        ERROR_SUCCESS => Ok(()),
        code => Err(DnsError::Os(code)),
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}
