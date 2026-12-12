#![forbid(unsafe_code)]
//! One authoritative desktop owner per directory. See FINDINGS.md for the
//! tracer's wire assumptions and Linux-only backing adapters.
pub mod adapters;
pub mod agents;
pub mod delivery;
pub mod drafts;
pub mod intake;
pub mod policy;
pub mod store;
pub mod sync;
pub mod views;
pub mod wake;
pub mod wire;

pub use intake::{Core, key};
pub use wire::{Error, Result, V, check, parse};

pub fn require(condition: bool, reason: &'static str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(Error(reason))
    }
}

/// Returns the crate name for workspace build and test verification.
pub const fn crate_name() -> &'static str {
    env!("CARGO_PKG_NAME")
}

#[cfg(test)]
mod tests {
    use super::crate_name;

    #[test]
    fn reports_expected_crate_name() {
        assert_eq!(crate_name(), "anteroom-core");
    }
}
