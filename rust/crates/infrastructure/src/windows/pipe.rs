//! The channel between the app and the service: one JSON line each way per connection.

use std::fs::{File, OpenOptions};
use std::future::Future;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::sync::Arc;
use std::time::{Duration, Instant};

use dnsc_core::error::DnsError;
use dnsc_core::privileged::Operation;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt};
use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
use windows_sys::Win32::System::Pipes::GetNamedPipeServerSessionId;

pub const PIPE_NAME: &str = r"\\.\pipe\dnschanger-service";

/// The session services run in. A normal program cannot create a pipe from there.
pub const SERVICE_SESSION: u32 = 0;

/// Read and write without `FILE_CREATE_PIPE_INSTANCE`, which `GENERIC_WRITE` would include.
const CLIENT_ACCESS: u32 = 0x0012_019B;

/// SYSTEM and Administrators: everything. Interactive users: read and write only.
const PIPE_SECURITY: &str = "D:(A;;GA;;;SY)(A;;GA;;;BA)(A;;0x12019b;;;IU)";

/// Lets a server check who is calling, never act as them.
const SECURITY_IDENTIFICATION: u32 = 0x0001_0000;

const MAX_LINE: u64 = 4096;

const CLIENT_LIMIT: Duration = Duration::from_secs(5);

const BUSY_LIMIT: Duration = Duration::from_secs(20);

const ERROR_PIPE_BUSY: i32 = 231;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendError {
    /// Nothing trustworthy is listening.
    NoService,
    Dns(DnsError),
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    SetDns {
        adapter: String,
        servers: Vec<std::net::Ipv4Addr>,
    },
    ResetDns {
        adapter: String,
    },
    Flush,
    SetInterface {
        name: String,
        enabled: bool,
    },
}

impl From<&Operation> for Request {
    fn from(operation: &Operation) -> Self {
        match operation.clone() {
            Operation::SetDns { adapter, servers } => Self::SetDns { adapter, servers },
            Operation::ResetDns { adapter } => Self::ResetDns { adapter },
            Operation::Flush => Self::Flush,
            Operation::SetInterface { name, enabled } => Self::SetInterface { name, enabled },
        }
    }
}

impl From<Request> for Operation {
    fn from(request: Request) -> Self {
        match request {
            Request::SetDns { adapter, servers } => Self::SetDns { adapter, servers },
            Request::ResetDns { adapter } => Self::ResetDns { adapter },
            Request::Flush => Self::Flush,
            Request::SetInterface { name, enabled } => Self::SetInterface { name, enabled },
        }
    }
}

#[derive(Serialize, Deserialize, Default)]
struct Response {
    error: Option<String>,
    #[serde(default)]
    code: u32,
}

impl From<Result<(), DnsError>> for Response {
    fn from(result: Result<(), DnsError>) -> Self {
        let Err(error) = result else {
            return Self::default();
        };

        let (name, code) = match error {
            DnsError::NoActiveAdapter => ("no_active_adapter", 0),
            DnsError::AdapterNotFound => ("adapter_not_found", 0),
            DnsError::NoAddress => ("no_address", 0),
            DnsError::UnknownServer => ("unknown_server", 0),
            DnsError::AccessDenied => ("access_denied", 0),
            DnsError::Os(code) => ("os", code),
        };

        Self {
            error: Some(name.into()),
            code,
        }
    }
}

impl Response {
    fn into_result(self) -> Result<(), DnsError> {
        Err(match self.error.as_deref() {
            None => return Ok(()),
            Some("no_active_adapter") => DnsError::NoActiveAdapter,
            Some("adapter_not_found") => DnsError::AdapterNotFound,
            Some("no_address") => DnsError::NoAddress,
            Some("unknown_server") => DnsError::UnknownServer,
            Some("access_denied") => DnsError::AccessDenied,
            Some(_) => DnsError::Os(self.code),
        })
    }
}

/// Asks the service to run `operation`. With `trusted_session` set, a server
/// running anywhere else is treated as no service at all.
pub fn send(
    pipe: &str,
    operation: &Operation,
    trusted_session: Option<u32>,
) -> Result<(), SendError> {
    let file = open(pipe)?;

    if let Some(expected) = trusted_session {
        let mut session = 0;

        // SAFETY: the handle is an open pipe and the pointer is a local.
        let known = unsafe { GetNamedPipeServerSessionId(file.as_raw_handle(), &mut session) };

        if known == 0 || session != expected {
            return Err(SendError::NoService);
        }
    }

    exchange(file, operation).map_err(|error| {
        SendError::Dns(DnsError::Os(error.raw_os_error().unwrap_or_default() as u32))
    })?
}

fn open(pipe: &str) -> Result<File, SendError> {
    let started = Instant::now();

    loop {
        let opened = OpenOptions::new()
            .access_mode(CLIENT_ACCESS)
            .security_qos_flags(SECURITY_IDENTIFICATION)
            .open(pipe);

        match opened {
            Ok(file) => return Ok(file),
            Err(error)
                if error.raw_os_error() == Some(ERROR_PIPE_BUSY)
                    && started.elapsed() < BUSY_LIMIT =>
            {
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(_) => return Err(SendError::NoService),
        }
    }
}

fn exchange(mut file: File, operation: &Operation) -> std::io::Result<Result<(), SendError>> {
    let mut line = serde_json::to_vec(&Request::from(operation))?;
    line.push(b'\n');
    file.write_all(&line)?;

    let mut reply = String::new();
    BufReader::new(file.take(MAX_LINE)).read_line(&mut reply)?;

    let response: Response = serde_json::from_str(&reply)?;

    Ok(response.into_result().map_err(SendError::Dns))
}

/// Serves one client at a time until `stop` resolves.
pub async fn serve<H>(pipe: &str, handler: H, stop: impl Future<Output = ()>) -> std::io::Result<()>
where
    H: Fn(Operation) -> Result<(), DnsError> + Send + Sync + 'static,
{
    let handler = Arc::new(handler);
    let mut server = create(pipe)?;

    tokio::pin!(stop);

    loop {
        tokio::select! {
            () = &mut stop => return Ok(()),
            connected = server.connect() => connected?,
        }

        // A client that misbehaves loses its turn; the server carries on.
        let _ = answer(&mut server, &handler).await;

        server.disconnect()?;
    }
}

async fn answer<H>(server: &mut NamedPipeServer, handler: &Arc<H>) -> std::io::Result<()>
where
    H: Fn(Operation) -> Result<(), DnsError> + Send + Sync + 'static,
{
    let mut line = String::new();

    {
        let mut reader = tokio::io::BufReader::new((&mut *server).take(MAX_LINE));
        tokio::time::timeout(CLIENT_LIMIT, reader.read_line(&mut line)).await??;
    }

    let request: Request = serde_json::from_str(&line)?;
    let handler = Arc::clone(handler);
    let result = tokio::task::spawn_blocking(move || handler(request.into())).await?;

    let mut reply = serde_json::to_vec(&Response::from(result))?;
    reply.push(b'\n');

    tokio::time::timeout(CLIENT_LIMIT, async {
        server.write_all(&reply).await?;
        server.flush().await?;

        // Wait for the client to close, so disconnecting cannot cut off the reply.
        let _ = server.read(&mut [0u8; 1]).await;

        std::io::Result::Ok(())
    })
    .await?
}

fn create(pipe: &str) -> std::io::Result<NamedPipeServer> {
    let text: Vec<u16> = PIPE_SECURITY.encode_utf16().chain([0]).collect();
    let mut descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();

    // SAFETY: the string is NUL terminated; the descriptor is freed below.
    let converted = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            text.as_ptr(),
            SDDL_REVISION_1,
            &mut descriptor,
            std::ptr::null_mut(),
        )
    };

    if converted == 0 {
        return Err(std::io::Error::last_os_error());
    }

    let mut attributes = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor,
        bInheritHandle: 0,
    };

    // SAFETY: the attributes and descriptor outlive the call, which copies them.
    let server = unsafe {
        ServerOptions::new()
            .first_pipe_instance(true)
            .reject_remote_clients(true)
            .max_instances(1)
            .create_with_security_attributes_raw(pipe, (&raw mut attributes).cast())
    };

    // SAFETY: allocated by the conversion above.
    unsafe { LocalFree(descriptor) };

    server
}
