//! What the app and the service say to each other: one JSON line each way per connection.

use std::io::{BufRead, BufReader, Read, Write};
use std::sync::Arc;
use std::time::Duration;

use dnsc_core::error::DnsError;
use dnsc_core::privileged::Operation;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// Raised when the messages change, so the app knows to replace an older service.
pub const VERSION: u32 = 1;

const MAX_LINE: u64 = 4096;

const CLIENT_LIMIT: Duration = Duration::from_secs(5);

/// Carries an operation to the service.
pub trait Channel {
    fn send(&self, operation: &Operation) -> Result<(), SendError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendError {
    /// Nothing trustworthy is listening.
    NoService,
    Dns(DnsError),
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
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
pub struct Response {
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
            DnsError::Unsupported => ("unsupported", 0),
            DnsError::NotApplied => ("not_applied", 0),
            DnsError::Os(code) => ("os", code),
        };

        Self {
            error: Some(name.into()),
            code,
        }
    }
}

impl Response {
    pub fn into_result(self) -> Result<(), DnsError> {
        Err(match self.error.as_deref() {
            None => return Ok(()),
            Some("no_active_adapter") => DnsError::NoActiveAdapter,
            Some("adapter_not_found") => DnsError::AdapterNotFound,
            Some("no_address") => DnsError::NoAddress,
            Some("unknown_server") => DnsError::UnknownServer,
            Some("access_denied") => DnsError::AccessDenied,
            Some("unsupported") => DnsError::Unsupported,
            Some("not_applied") => DnsError::NotApplied,
            Some(_) => DnsError::Os(self.code),
        })
    }
}

/// The app's half: sends the request and reads the reply.
pub(crate) fn exchange(
    mut stream: impl Read + Write,
    operation: &Operation,
) -> std::io::Result<Result<(), SendError>> {
    let mut line = serde_json::to_vec(&Request::from(operation))?;
    line.push(b'\n');
    stream.write_all(&line)?;

    let mut reply = String::new();
    BufReader::new(stream.take(MAX_LINE)).read_line(&mut reply)?;

    let response: Response = serde_json::from_str(&reply)?;

    Ok(response.into_result().map_err(SendError::Dns))
}

/// The service's half: answers the one request of a connection.
pub(crate) async fn answer<S, H>(server: &mut S, handler: &Arc<H>) -> std::io::Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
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
