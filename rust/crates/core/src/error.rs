#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("the first DNS address is required")]
    MissingPrimary,

    #[error("the first DNS address is not valid")]
    InvalidPrimary,

    #[error("the second DNS address is not valid")]
    InvalidSecondary,

    #[error("both DNS addresses are the same")]
    DuplicateAddresses,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DnsError {
    #[error("no network adapter with a connection was found")]
    NoActiveAdapter,

    #[error("the selected network adapter was not found")]
    AdapterNotFound,

    #[error("the server has no IPv4 address")]
    NoAddress,

    #[error("the server is not in the list")]
    UnknownServer,

    #[error("administrator rights are required")]
    AccessDenied,

    #[error("this system is not supported")]
    Unsupported,

    #[error("the system did not use the new DNS")]
    NotApplied,

    #[error("system error {0}")]
    Os(u32),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StoreError {
    #[error("could not read the data file: {0}")]
    Read(String),

    #[error("could not write the data file: {0}")]
    Write(String),

    #[error("the data file is damaged: {0}")]
    Corrupt(String),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ServiceError {
    #[error(transparent)]
    Dns(#[from] DnsError),

    #[error(transparent)]
    Store(#[from] StoreError),
}
