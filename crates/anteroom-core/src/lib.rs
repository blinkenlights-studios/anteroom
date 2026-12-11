#![forbid(unsafe_code)]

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
