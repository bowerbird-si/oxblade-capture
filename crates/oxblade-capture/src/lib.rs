//! Rust port of ryangjchandler/blade-capture-directive: inline, reusable partials for oxblade: @capture stores a block in a variable and @endcapture closes it, and the variable is called later with arguments.
//!
//! Upstream: <https://github.com/ryangjchandler/blade-capture-directive>
//!
//! ```
//! assert_eq!(oxblade_capture::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!oxblade_capture::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
