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
