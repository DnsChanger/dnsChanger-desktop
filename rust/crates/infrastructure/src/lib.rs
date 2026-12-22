pub mod http;
mod json_repository;
mod legacy;
pub mod linux;
pub mod log;
pub mod mock;
pub mod old_app;
pub mod probe;
pub mod protocol;
pub mod routed;
pub mod update;

#[cfg(windows)]
pub mod windows;

pub use json_repository::JsonAppDataRepository;
