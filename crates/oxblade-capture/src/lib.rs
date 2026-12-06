//! Rust port of ryangjchandler/blade-capture-directive: `@capture` and `@endcapture` for oxblade, inline
//! partials that a template stores in a variable and calls later with arguments.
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
