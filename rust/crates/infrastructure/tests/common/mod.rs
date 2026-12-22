//! A recording stand-in for the Linux command-line tools.

// Each test file uses only part of this.
#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::HashMap;

use dnsc_core::error::DnsError;
use dnsc_infrastructure::linux::tool::Tools;

#[derive(Default)]
pub struct FakeTools {
    pub calls: RefCell<Vec<String>>,
    replies: RefCell<HashMap<String, Result<String, DnsError>>>,
}

impl FakeTools {
    /// Calls not named here succeed with no output.
    pub fn answer(&self, call: &str, output: &str) {
        self.replies
            .borrow_mut()
            .insert(call.into(), Ok(output.into()));
    }

    pub fn fail(&self, call: &str, error: DnsError) {
        self.replies.borrow_mut().insert(call.into(), Err(error));
    }

    /// The calls that change something.
    pub fn changes(&self) -> Vec<String> {
        let changing = [" modify ", " reapply ", " flush-caches", "restart "];

        self.calls
            .borrow()
            .iter()
            .filter(|call| changing.iter().any(|word| call.contains(word)))
            .cloned()
            .collect()
    }
}

impl Tools for &FakeTools {
    fn run(&self, tool: &str, arguments: &[&str]) -> Result<String, DnsError> {
        let call = format!("{tool} {}", arguments.join(" "));
        self.calls.borrow_mut().push(call.clone());

        self.replies
            .borrow()
            .get(&call)
            .cloned()
            .unwrap_or_else(|| Ok(String::new()))
    }
}

/// A new empty folder for one test.
pub fn scratch(name: &str) -> std::path::PathBuf {
    let folder = std::env::temp_dir().join(format!("dnsc-{name}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&folder).unwrap();

    folder
}
