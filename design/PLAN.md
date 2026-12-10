# Plan

Internal, for maintainers. The public face of this plan is `parity.toml` and the README's parity and
differences sections. It was reviewed by an independent reviewer before any Rust was written; the decisions
below fold in that review.

## What is ported

`ryangjchandler/blade-capture-directive` 1.1.1 (MIT) adds two directives to Blade.
`@capture($hello, $name, $greeting = 'Hello')` … `@endcapture` stores the block between them in `$hello` as a
closure. Calling `$hello('world')` renders the block with its parameters, over a copy of the bindings in scope
where the block stood, and returns an `HtmlString`. The package is 30 lines of PHP: two static methods that
return compiled PHP, and a service provider that registers them. Everything else is Blade and PHP doing the
work.

The port keeps that shape. The engine does the work; this package is the argument parser, the registration and
the whitespace.

## Dependency: template closures in oxblade

oxblade 0.3.3 had no extension point that turns a block into a callable value. Regions compile a body to a
sub-program and render it in place; block directives render their body before the callback runs. The gap was
[bowerbird-si/oxblade#56](https://github.com/bowerbird-si/oxblade/issues/56). Its design record is
`design/decisions/issue-56-template-closures.md` in oxblade (merged on 5 December 2026), and the engine work
merged as [bowerbird-si/oxblade#142](https://github.com/bowerbird-si/oxblade/pull/142). The package builds on
the first oxblade release that includes it.

Decisions the oxblade owner took on the design:

- Each call runs in a fresh renderer on the caller's request: the same budget and depth chain, and the shared
  stack and once store.
- Sections and fragments do not exist inside a closure body: `@section`, `@parent`, `@yield` and the fragment
  directives are a compile error at their span, in the body and in regions nested in it. This is a documented
  difference from Laravel.
- Every echo of a result charges again.
- The migrator gets a generic rule, a `closures` entry in the migration config's `[extensions]` section.
- Depth and work charges use the WP63 work meter.

Two refinements the implementation makes on the design record's API sketch, both from the plan review:

- **The header is parsed at compile time.** The package hands the engine a parser for its opener text. The
  compiler stores the target, the parameters and their defaults on the program node, so `check` knows the
  arity without rendering and a malformed opener fails even inside a branch that never runs. Laravel's own
  directive handlers are compile-time functions too.
- **The whitespace is registration data.** The lead and trail text of a call and the text written where the
  block stands are set at registration. No render-time callback is needed.

Two rules the engine's tests must pin down:

- **No view finalization for the closure's buffer.** A region body is finalised as a view and left-trimmed.
  Laravel trims the rendered view, not the buffer the closure returns, so a leading `A: [` before a call
  exposes the difference. The body's bytes stay as they are, between the lead and trail text.
- **The closer keeps Laravel's policy.** `@endcapture(1,2)` is accepted and the arguments are dropped, where a
  region closer rejects them.

The engine work is merged, and the crate builds on the published engine, oxblade 0.5.

## Template syntax

Rust Blade writes variables without `$`, so the directive keeps PHP's shape and drops the sigils.

| PHP | Rust Blade |
| --- | --- |
| `@capture($hello)` | `@capture(hello)` |
| `@capture($hello, $name)` | `@capture(hello, name)` |
| `@capture($hello, $name, $greeting = 'Hello')` | `@capture(hello, name, greeting = 'Hello')` |
| `@capture($hello,)`, `@capture($hello, $name,)` | `@capture(hello,)`, `@capture(hello, name,)` |
| `{{ $hello('world') }}` | `{{ hello('world') }}` |
| `@capture($parts['a'], $n)` | none: capture into a name, then `@let` |

## The header grammar

The package parses the opener text itself, as upstream does. The grammar is deliberately narrow, because a
tokeniser that only counts brackets and quotes cannot split every Rust expression at a comma.

1. **Target.** The text up to the first top-level comma is the target. It must be a name, by the
   engine's identifier rules: a letter or `_`, then letters, digits or `_`. Anything else is a compile
   error at the target.
2. **Parameters.** The rest is a comma-separated list, split at commas that are not inside quotes,
   comments, parentheses, brackets or braces. A trailing comma is allowed. An empty item before that
   comma is an error.
3. **A parameter** is `name` or `name = default`. Names follow the target's rule and may not repeat. The
   default is Rust Blade expression text with no top-level comma: a closure with several parameters is not
   allowed there, and the error says so. An empty default is an error.
4. **Strings and comments** are skipped as the engine skips them: `'it\'s'`, `"x,y)"`, a newline inside a
   double-quoted string, `// …` to the end of the line and `/* … */`.
5. **Effective arity.** Every position up to the last parameter without a default is mandatory, as in PHP:
   `f(a = 'A', b)` requires two arguments.
6. **When it fails.** At compile time, in every branch, with the error at the offending text.

Upstream splits at the first comma and leaves the rest to PHP's own parser, so commas inside a default are
fine there. The port's tokeniser gives the same result for every default PHP accepts.

Each default is compiled by the engine against the opener's span and evaluated on each call for a missing
argument, in the scope captured at the definition. Defaults do not see other parameters.

## Whitespace

Laravel's compiled directive writes fixed padding, and the port reproduces it byte for byte:

- eight spaces before the body, on every call;
- a newline and twelve spaces after the body, on every call;
- a newline and twelve spaces before the opener's PHP, and eight spaces after the closer's PHP.

Nothing else is written between the opener and the closer: the body is not rendered where the block stands.
The package passes the first two to the engine as the closure's lead and trail text and writes a newline and
twenty spaces where the block stands. The opener and the closer keep the newline that follows them, and the
body is the text between the two directives, byte for byte.

The first implementation wrote only eight spaces at the opener. Nine cases put a block where text follows
it, inside a loop, a section or another block, and showed the missing newline and twelve spaces: upstream's
strings open with `\n            <?php`, which PHP prints before the opener's code runs.

## Public API

| Item | Upstream equivalent |
| --- | --- |
| `oxblade_capture::extend(builder) -> Result<EnvironmentBuilder<L>>` | the two `Blade::directive` calls |
| `oxblade_capture::laravel::CaptureServiceProvider` (feature `laravel`), through `try_register_blade_extensions` | `BladeCaptureDirectiveServiceProvider` |

`extend` works on an `EnvironmentBuilder`, so an application calls it where it builds its engine. The
registration is fallible, because the engine rejects a name that is already a directive. Laravel for Rust has
no package discovery: the application adds the provider to its provider list, as for every package.

The header parser stays private to the crate. It becomes public when an editor or checker integration gives a
reason, not before.

Upstream also declares a container alias, `BladeCaptureDirective`, for a facade class it does not ship. It
resolves to nothing in PHP and has no equivalent here; it is not an ability and has no row.

## How the tests compare

A case directory has up to three expectations, and every Rust test runs in exactly one mode:

| Files in the case | What the Rust test asserts |
| --- | --- |
| `template.blade.html`, PHP fixture with `html` | Byte equality with the PHP fixture. |
| `expect.json`, `rust-expectation.json` with `mode: "error"` | The render fails at the named phase (`compile` or `render`) with a diagnostic that contains the given text. The text names this failure, so an unrelated error cannot pass. |
| `rust-expectation.json` with `mode: "difference"` | The port renders exactly the given bytes, which differ from PHP's on purpose. The row is `diverged`. |
| `php-only.txt` | Nothing on the Rust side; the row is `diverged` and the reason stands on PHP's fixture. |

`expect.json` is the oracle's own contract: PHP must raise exactly that class, and the regeneration stops
when it does not.

## Build order

1. **Oracle and matrix.** The 96 cases, the fixtures from the pinned image, `parity.toml` with every ability,
   and the README's differences. Reviewed against the PHP package.
2. **Template closures in oxblade.** Not this repository; it gates everything below.
3. **One real render, end to end.** The registration, the header parser and a test that renders
   `@capture(hello, name)` with the exact whitespace. A mapped error for a call before the definition comes
   with it.
4. **The rest, row by row.** Each row of `parity.toml` lands with its cases, its test in
   `crates/oxblade-capture/tests/conformance.rs`, and its status changed from `planned` to `covered` with the
   test function and the fixture ids named.
5. **The Laravel provider**, with a test that boots an application, adds the provider and renders a capture,
   without registering the directive by hand.
6. **Docs and README.** Written against the working crate; the quick start moves from the version print to a
   rendered template.
7. **Release audit and release.** As the standards require.

## Differences

`parity.toml` has the complete list with reasons; the README's "Differences from PHP" repeats each in plain
words. They fall in three groups:

- **Not built in this port, and engine work if ever:** named arguments, variadic parameters, type
  declarations, by-reference parameters.
- **Upstream implementation details the port does not copy:** the hidden `$args` variable, the restriction of
  defaults to constant expressions, any target but a name.
- **What the engines are:** a copy of bindings rather than shared objects; no recursion without shared
  objects; no sections or fragments in a body; Rust Blade only where upstream runs PHP.
