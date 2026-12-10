# Security

A captured block is template code that runs later. This page says who may write that code, what the package and the engine enforce, and what stays with the application.

## Scope: templates you trust

`oxblade_capture::extend` registers the directive pair on an ordinary oxblade environment. Templates on that environment are source the application trusts: they can call helpers and reach view data, as any Blade template can. oxblade's restricted policy for untrusted templates takes no application registrations, so `@capture` is not available under it. This release is for templates the application ships or otherwise trusts.

## What the package enforces

**Echoes inside a body escape strings.** `{{ value }}` inside a captured body escapes a string, exactly as outside one: markup in the string comes out as text. A value that the application already marked as trusted HTML prints as it is, as everywhere in oxblade.

**A call returns a trusted HTML fragment.** `{{ hello('world') }}` prints the body's markup unescaped, because a call returns trusted HTML, as PHP's `HtmlString` does. Use a capture in HTML body content. It is not escaped for an attribute, a URL or a script: inserted there, its bytes go in as they are, even when the body escapes the values it prints, because that escaping leaves spaces and `=` untouched. Encode data for the destination separately.

**Raw echoes stay the engine's rule.** `{!! … !!}` prints a value unescaped only when the value is trusted HTML; oxblade rejects it for an ordinary string. The package adds nothing there and takes nothing away.

**The body is Rust Blade.** The PHP package runs whatever PHP stands in the body. The port runs the body as Rust Blade only: no PHP, no `@php` block.

**Sections do not cross into a body.** A captured body renders in a renderer of its own, so a body cannot register or read the enclosing view's sections.

**A chain of calls is bounded.** Each call is one view level in oxblade's depth limit and charges the render's output, work and expansion budgets, which the host sets. A body that calls blocks in a chain stops at the depth limit.

## What the application is responsible for

- **The arguments passed to a block.** Arguments are data. A block that echoes them with `{{ }}` escapes strings; one that echoes them raw does what the template says.
- **Where a result is placed.** A capture's result is trusted HTML for body content. An attribute, a URL or a script needs its own encoding, which a captured body does not provide.
- **Registration.** `extend` registers two names on the engine. A host that lets applications or packages register directives decides who may use the names `capture` and `endcapture`.

## Reporting a vulnerability

See [SECURITY.md](../SECURITY.md) for how to report a problem privately.
