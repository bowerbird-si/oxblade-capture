# Migrating from PHP

This page lists each construct of ryangjchandler/blade-capture-directive next to the form the port will give it in Rust Blade, for templates that move once the port is released.

None of the Rust Blade forms on this page work today. The port is designed and its PHP oracle exists, but the
engine feature it needs is not released. Treat this page as the target, not as a working guide.

## The block

Rust Blade writes a variable without `$`. The directives keep their names and their shape.

| PHP | Rust Blade |
| --- | --- |
| `@capture($hello)` | `@capture(hello)` |
| `@capture($hello, $name)` | `@capture(hello, name)` |
| `@capture($hello, $name, $greeting = 'Hello')` | `@capture(hello, name, greeting = 'Hello')` |
| `@capture($hello,)` and `@capture($hello, $name,)` | `@capture(hello,)` and `@capture(hello, name,)` |
| `@endcapture` | `@endcapture` |

A default value is a Rust Blade expression, converted by the ordinary rules of `oxblade migrate`:
`['k' => 'v']` becomes `{'k': 'v'}` and `null` becomes `None`. It may not contain a comma at the top level, so
a closure with several parameters is not allowed there. The migration config will list the directive, so that
the migrator knows its arguments are a target and parameters:

```toml
[extensions]
closures = ["capture"]
```

## Calling the block

| PHP | Rust Blade |
| --- | --- |
| `{{ $hello('world') }}` | `{{ hello('world') }}` |
| `{!! $hello('world') !!}` | `{!! hello('world') !!}` |
| `$hello('team', 'Yo')` with a default for `$greeting` | `hello('team', 'Yo')` |

The result is trusted HTML in both engines, so neither form escapes the block's markup. Echoes inside the
block still escape. Printing the variable without calling it is an error in both.

## What will be different

These PHP forms have no Rust Blade form. The README's "Differences from PHP" says why for each.

| PHP | In the port |
| --- | --- |
| `$hello(b: 'y')` | Pass the arguments in order. |
| `@capture($f, ...$rest)` | Pass a list and iterate it in the body. |
| `int $n`, `&$x` in the parameter list | No type declarations and no write-back. |
| `$greeting = PHP_EOL` in the parameter list | Write the value. A default may be any other Rust Blade expression. |
| `@capture($parts['a'], $n)`, `@capture($list[], $n)` | Capture into a name, then build the map or list with `@let`. |
| A `@section` or `@fragment` inside the captured block | Not allowed: a compile error inside a captured body. |
| A PHP object the block reads | The binding is copied: a map changed after the definition is not seen. |

The registration of the directives is Rust code, not a template construct. The README will show it once the
crate can be installed.
