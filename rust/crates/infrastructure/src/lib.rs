mod json_repository;
mod legacy;

#[cfg(windows)]
pub mod windows;

pub use json_repository::JsonAppDataRepository;
