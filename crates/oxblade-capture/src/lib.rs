//! Rust port of [`ryangjchandler/blade-capture-directive`]: `@capture` and `@endcapture` for oxblade.
//!
//! A captured block is an inline partial. The template stores it in a variable and calls it later
//! with arguments; each call renders the block over a copy of the bindings that were visible where
//! the block stood, and returns trusted HTML.
//!
//! [`extend`] registers the directive pair on an oxblade environment builder. With the `laravel`
//! feature, [`laravel::CaptureServiceProvider`] does it for a Laravel for Rust application.
//!
//! [`ryangjchandler/blade-capture-directive`]: https://github.com/ryangjchandler/blade-capture-directive
#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(feature = "laravel")]
pub mod laravel;

mod header;

use oxblade::{closures::ClosureStyle, engine::EnvironmentBuilder, loader::Loader, region::Registration};

/// The opener, as `Blade::directive('capture', …)` registers it.
const OPEN: &str = "capture";
/// The closer, as `Blade::directive('endcapture', …)` registers it.
const CLOSE: &str = "endcapture";

/// Registers `@capture` and `@endcapture` on an oxblade environment builder.
///
/// PHP equivalent: `BladeCaptureDirectiveServiceProvider` registers the two directives with
/// `Blade::directive` when the package is discovered. Laravel for Rust has no package discovery,
/// so call this where the application builds its engine:
///
/// ```
/// use oxblade::engine::Environment;
/// use oxblade::loader::MemoryLoader;
///
/// fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let engine = oxblade_capture::extend(Environment::builder(MemoryLoader::new()))?.build();
///     let html = engine.render_str(
///         concat!(
///             "@capture(hello, name, greeting = 'Hello')\n",
///             "    {{ greeting }}, {{ name }}!\n",
///             "@endcapture\n",
///             "{{ hello('world') }}\n",
///         ),
///         Default::default(),
///     )?;
///     assert_eq!(html, "Hello, world!\n\n            \n");
///     Ok(())
/// }
/// ```
///
/// Registering the pair again replaces the earlier registration. The names are case-sensitive,
/// as Laravel's custom directives are.
///
/// # Errors
///
/// Returns the engine's error when a directive of another kind already uses `capture` or
/// `endcapture`.
pub fn extend<L: Loader>(builder: EnvironmentBuilder<L>) -> oxblade::error::Result<EnvironmentBuilder<L>> {
    builder.closure_directive(
        OPEN,
        CLOSE,
        Registration::new("oxblade-capture", "1"),
        style(),
        header::parse,
    )
}

/// The whitespace Laravel's compiled directive writes around the body.
///
/// Upstream's compiled code puts a newline and twelve spaces before the opener's PHP, eight
/// spaces before the body, a newline and twelve spaces after it, and eight spaces after the
/// closer's PHP. Nothing else is written in between, so a newline and twenty spaces stand where
/// the block does. They are part of the bytes PHP renders.
fn style() -> ClosureStyle {
    ClosureStyle {
        lead: "        ".into(),
        trail: "\n            ".into(),
        at_site: "\n                    ".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxblade::{engine::Environment, loader::MemoryLoader};

    fn engine() -> Environment<MemoryLoader> {
        extend(Environment::builder(MemoryLoader::new())).unwrap().build()
    }

    fn render(template: &str) -> oxblade::error::Result<String> {
        engine().render_str(template, Default::default())
    }

    #[test]
    fn the_pair_renders_laravel_s_bytes() {
        assert_eq!(
            render(concat!(
                "@capture(hello, name, greeting = 'Hello')\n",
                "    {{ greeting }}, {{ name }}!\n",
                "@endcapture\n",
                "\n",
                "{{ hello('sky') }}\n",
                "{{ hello('sea', 'Yo') }}\n",
            ))
            .unwrap(),
            "Hello, sky!\n\n            \n        \n    Yo, sea!\n\n            \n"
        );
    }

    #[test]
    fn a_malformed_opener_fails_at_compile_time() {
        let error = render("@capture(parts['a'], n) x @endcapture\n").unwrap_err();
        assert!(
            matches!(error.kind, oxblade::error::ErrorKind::Compile),
            "{error}"
        );
        assert!(error.to_string().contains("target"), "{error}");
    }

    #[test]
    fn capture_calls_bind_labels_by_position() {
        let html = render(concat!(
            "@capture(f, a = 'x', b = 'z')\n",
            "[{{ a }}|{{ b }}]\n",
            "@endcapture\n",
            "{{ f(b: 'y') }}",
        ))
        .unwrap();
        assert_eq!(html, "[y|z]\n\n            ");
    }

    #[test]
    fn a_capture_rejects_a_variadic_parameter() {
        let error = render("@capture(f, ...rest){{ rest }}@endcapture").unwrap_err();
        assert!(
            error.to_string().contains("`...rest` is not a parameter"),
            "{error}"
        );
    }

    #[test]
    fn a_capture_rejects_a_parameter_type_declaration() {
        let error = render("@capture(f, int n){{ n }}@endcapture").unwrap_err();
        assert!(
            error.to_string().contains("does not follow a parameter"),
            "{error}"
        );
    }

    #[test]
    fn a_capture_rejects_a_by_reference_parameter() {
        let error = render("@capture(f, &x){{ x }}@endcapture").unwrap_err();
        assert!(error.to_string().contains("`&x` is not a parameter"), "{error}");
    }

    #[test]
    fn a_capture_body_rejects_php() {
        let error = render("@capture(f)@php echo 'outside'; @endphp@endcapture{{ f() }}").unwrap_err();
        assert!(
            error.to_string().contains("PHP is not supported in Rust Blade"),
            "{error}"
        );
    }

    #[test]
    fn calls_between_captures_consume_the_render_depth_budget() {
        use oxblade::engine::{Limits, Options};

        let template = concat!(
            "@capture(first)\nleaf\n@endcapture\n",
            "@capture(second){{ first() }}@endcapture\n",
            "@capture(third){{ second() }}@endcapture\n",
            "{{ third() }}",
        );
        let at_depth = |depth| {
            extend(
                Environment::builder(MemoryLoader::new())
                    .options(Options::default().with_limits(Limits::new().with_depth(depth))),
            )
            .unwrap()
            .build()
            .render_str(template, Default::default())
        };
        assert!(at_depth(4).unwrap().contains("leaf"));
        let error = at_depth(3).unwrap_err();
        assert_eq!(
            error.limit_kind(),
            Some(oxblade::error::LimitKind::Depth),
            "{error}"
        );
    }

    #[test]
    fn a_default_is_read_from_its_own_bytes() {
        for (opener, expected) in [
            ("f, n = 123 , other = 0", "[123|0]"),
            ("f, n = 'é'  , other = 0", "[é|0]"),
        ] {
            let template = format!(
                "@capture({opener})\n    [{{{{ n }}}}|{{{{ other }}}}]\n@endcapture\n{{{{ f() }}}}\n"
            );
            assert_eq!(
                render(&template).unwrap(),
                format!("{expected}\n\n            \n"),
                "{opener}"
            );
        }
    }

    #[test]
    fn comments_in_the_opener_are_not_syntax() {
        assert_eq!(
            render(concat!(
                "@capture(f, a = 1/* , note */, b = 2 /* | */)\n",
                "    [{{ a }}|{{ b }}]\n",
                "@endcapture\n",
                "{{ f() }}\n",
            ))
            .unwrap(),
            "[1|2]\n\n            \n"
        );
    }

    #[test]
    fn names_use_the_engine_s_identifier_rules() {
        assert_eq!(
            render(concat!(
                "@capture(café, prénom)\n",
                "    Bonjour, {{ prénom }} !\n",
                "@endcapture\n",
                "{{ café('Ada') }}\n",
            ))
            .unwrap(),
            "Bonjour, Ada !\n\n            \n"
        );
    }
}
