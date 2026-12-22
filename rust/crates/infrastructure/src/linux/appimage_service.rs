//! An AppImage has no installer, so the app installs the service it carries.

use std::fs;
use std::path::Path;

use dnsc_core::error::DnsError;

use super::io_error;
use super::tool::Tools;

/// pkexec's exit codes for a prompt that was declined or could not be shown.
const DECLINED: [u32; 2] = [126, 127];

/// `installed` is the protocol of the service there is, if there is one.
pub fn needed(installed: Option<u32>, bundled: u32) -> bool {
    installed != Some(bundled)
}

/// Root cannot read an AppImage's mount, so the service is copied out of it first, into a
/// folder of `temporary` only this user can write.
pub fn install_from(tools: impl Tools, bundled: &Path, temporary: &Path) -> Result<(), DnsError> {
    let folder = temporary.join("dnschanger-setup");
    // Left over from an earlier attempt, or planted: either way it goes.
    let _ = fs::remove_dir_all(&folder);

    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = fs::DirBuilder::new();

    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;

        builder.mode(0o700);
    }

    builder.create(&folder).map_err(io_error)?;

    let copy = folder.join("dnsc-service");
    let result = fs::copy(bundled, &copy)
        .map_err(io_error)
        .and_then(|_| tools.run("pkexec", &[&copy.display().to_string(), "install"]));
    let _ = fs::remove_dir_all(&folder);

    match result {
        Err(DnsError::Os(code)) if DECLINED.contains(&code) => Err(DnsError::AccessDenied),
        other => other.map(|_| ()),
    }
}
