# Security

A captured block is template code that runs later. This page says what the package and the engine enforce, and what stays with the application.

## What the package enforces

**Echoes inside a body escape.** `{{ value }}` inside a captured body escapes HTML entities, exactly as outside one. A value that holds markup comes out as text.

**A call returns trusted HTML.** `{{ hello('world') }}` prints the body's markup unescaped, because a call returns trusted HTML, as PHP's `HtmlString` does. The body is template markup the author wrote; the values it echoes are data.

**The body is Rust Blade.** The PHP package runs whatever PHP stands in the body. The port runs the body as Rust Blade only: no PHP, no `@php` block.

**Sections do not cross into a body.** A captured body renders in a renderer of its own, so a body cannot register or read the enclosing view's sections.

**A template cannot grow without bound.** Each call is one view level in oxblade's depth limit and charges the render's output, work and expansion budgets, which the host sets. A body that calls blocks in a chain stops at the depth limit.

## What the application is responsible for

- **Which templates run.** The package is meant for templates the application ships. A host that renders templates from an untrusted source keeps the engine's limits and its template safety policy in place; see the [oxblade documentation](https://oss.bowerbird.si/oxblade/) on template safety.
- **Raw echoes.** `{!! … !!}` inside a body prints a value unescaped, as anywhere else. The package adds no protection there.
- **The arguments passed to a block.** Arguments are data. A block that echoes them with `{{ }}` escapes them; one that echoes them raw does what the template says.
- **Registration.** `extend` registers two names on the engine. A host that lets applications or packages register directives decides who may use the names `capture` and `endcapture`.

## Reporting a vulnerability

See [SECURITY.md](../SECURITY.md) for how to report a problem privately.
