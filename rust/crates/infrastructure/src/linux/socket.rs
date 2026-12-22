//! The channel between the app and the service on Linux: a Unix socket anyone can reach,
//! where the kernel says who is calling.

use std::future::Future;
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use dnsc_core::error::DnsError;
use dnsc_core::privileged::Operation;
use tokio::net::UnixListener;

use super::io_error;
use crate::protocol::{Channel, SendError, answer, exchange};

pub const SOCKET_PATH: &str = "/run/dnschanger/service.sock";

/// Longer than any operation takes, the wait behind other clients included.
const REPLY_LIMIT: Duration = Duration::from_secs(30);

/// The app's side of the socket.
pub struct UnixChannel {
    path: PathBuf,
    trusted_uid: Option<u32>,
}

impl UnixChannel {
    /// With `trusted_uid` set, a server run by anyone else is treated as no service.
    pub fn new(path: PathBuf, trusted_uid: Option<u32>) -> Self {
        Self { path, trusted_uid }
    }
}

impl Channel for UnixChannel {
    fn send(&self, operation: &Operation) -> Result<(), SendError> {
        let stream = UnixStream::connect(&self.path).map_err(|_| SendError::NoService)?;

        if self
            .trusted_uid
            .is_some_and(|trusted| peer_uid(&stream) != Some(trusted))
        {
            return Err(SendError::NoService);
        }

        let failed = |error: std::io::Error| SendError::Dns(io_error(error));
        stream.set_read_timeout(Some(REPLY_LIMIT)).map_err(failed)?;

        exchange(stream, operation).map_err(failed)?
    }
}

fn peer_uid(stream: &UnixStream) -> Option<u32> {
    let mut credentials = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut length = size_of::<libc::ucred>() as libc::socklen_t;

    // SAFETY: the pointers are to locals of the size passed.
    let status = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&raw mut credentials).cast(),
            &mut length,
        )
    };

    (status == 0).then_some(credentials.uid)
}

/// Serves one client at a time until `stop` resolves. A caller `allowed` refuses gets
/// "access denied".
pub async fn serve<H>(
    path: &Path,
    handler: H,
    allowed: fn(u32) -> bool,
    stop: impl Future<Output = ()>,
) -> std::io::Result<()>
where
    H: Fn(Operation) -> Result<(), DnsError> + Send + Sync + 'static,
{
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }

    // Left behind by a service that was killed.
    let _ = std::fs::remove_file(path);

    let listener = UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o666))?;

    let handler = Arc::new(handler);

    tokio::pin!(stop);

    loop {
        let mut stream = tokio::select! {
            () = &mut stop => return Ok(()),
            accepted = listener.accept() => accepted?.0,
        };

        let uid = stream.peer_cred().ok().map(|credentials| credentials.uid());
        let handler = Arc::clone(&handler);
        let checked = Arc::new(move |operation| match uid {
            Some(uid) if allowed(uid) => handler(operation),
            _ => Err(DnsError::AccessDenied),
        });

        // A client that misbehaves loses its turn; the server carries on.
        let _ = answer(&mut stream, &checked).await;
    }
}
