#![forbid(unsafe_code)]

pub mod store;
pub mod wire;

pub use wire::{Error, Result, V, check, parse};

pub fn require(condition: bool, reason: &'static str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(Error(reason))
    }
}
