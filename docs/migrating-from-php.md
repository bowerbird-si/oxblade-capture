# Migrating from PHP

Maps `ryangjchandler/blade-capture-directive` syntax and differences to oxblade-capture and `oxblade migrate`.

The page moves a template from the PHP package, on Laravel, to `oxblade-capture`, on oxblade. The templates of the conformance suite go through the same change: 87 of its 96 cases render the same bytes in both engines.

## The registration

PHP registers the two directives through Composer package discovery. In Rust the registration is one call where the application builds its engine:

| PHP | Rust |
| --- | --- |
| `BladeCaptureDirectiveServiceProvider` (discovered) | `oxblade_capture::extend(builder)` |
| the same, in a Laravel for Rust application | `oxblade_capture::laravel::CaptureServiceProvider` |

[Getting started](getting-started.md) shows both. The PHP package also declares a container alias, `BladeCaptureDirective`, for a class it does not ship. The port has no alias.

## The block

Side by side, PHP Blade capture definitions and calls drop the `$` prefix in oxblade:

```blade
{{-- PHP Blade (ryangjchandler/blade-capture-directive) --}}
@capture($badge, $text, $kind = 'info')
    <span class="badge-{{ $kind }}">{{ $text }}</span>
@endcapture
{{ $badge('New') }}
```

```blade
{{-- oxblade (oxblade-capture) --}}
@capture(badge, text, kind = 'info')
    <span class="badge-{{ kind }}">{{ text }}</span>
@endcapture
{{ badge('New') }}
```

Rust Blade writes a variable without `$`. The directives keep their names and their shape.

| PHP | Rust Blade |
| --- | --- |
| `@capture($hello)` | `@capture(hello)` |
| `@capture($hello, $name)` | `@capture(hello, name)` |
| `@capture($hello, $name, $greeting = 'Hello')` | `@capture(hello, name, greeting = 'Hello')` |
| `@capture($hello,)` and `@capture($hello, $name,)` | `@capture(hello,)` and `@capture(hello, name,)` |
| `@endcapture` | `@endcapture` |
| `@endcapture(1,2)`: the arguments are dropped | the same |

## Calling the block

| PHP | Rust Blade |
| --- | --- |
| `{{ $hello('world') }}` | `{{ hello('world') }}` |
| `{!! $hello('world') !!}` | `{!! hello('world') !!}` |
| `$hello('team', 'Yo')` with a default for `$greeting` | `hello('team', 'Yo')` |
| `@if ($f('x'))` | `@if (filled(f('x')))`: a call returns HTML, not a condition |
| `{{ true ? $f(1) : 'no' }}` | `{{ if true { f(1) } else { 'no' } }}` |
| `@php($r = $f(1))` | `@let(r = f(1))` |
| `<p title="{{ $b('<t>') }}">` | `<p title="{{ b('<t>') }}">` |

The result is trusted HTML in both engines, so neither form escapes the block's markup. Echoes inside the block still escape. Printing the variable without calling it is an error in both.

## The migrator

`oxblade migrate` converts the opener's arguments once the migration config lists the directive:

```toml
[extensions]
closures = ["capture"]
```

It drops `$` from the target and the parameter names, keeps `=`, and converts each default by the ordinary expression rules: `['k' => 'v']` becomes `{'k': 'v'}` and `null` becomes `None`. A default that is not a plain variable with an expression, such as a type declaration, a reference or unpacking, is left as a TODO for you to rewrite.

## What is different

These twelve abilities have no equivalent in the port. Each has a test that shows what the port does, and the conformance suite keeps PHP's own result as a fixture where PHP has one.

| PHP | In the port | Do this instead |
| --- | --- | --- |
| `$greeting = strtoupper('hi')` or a constant such as `PHP_EOL` as a default | PHP accepts constant expressions only and stops with a fatal error. The port evaluates any Rust Blade expression, on each call, in the captured scope. A closure with several parameters is a compile error. | Use the expression you need. For a PHP constant, write the value. |
| `$hello(b: 'y')` | Capture calls bind by position even with labels. | Pass the arguments in order. |
| `@capture($f, ...$rest)` | Variadic parameters are not built. | Pass a list and iterate it in the body. |
| `int $n` in the parameter list | Type declarations are not built. Template values are dynamic. | A value of the wrong type fails in the expression that uses it. |
| `&$x` in the parameter list | By-reference parameters are not built. The body cannot write back. | Return what the body computes through the call, or use a helper. |
| A parameter named `$args` | PHP stops with a fatal error, because the package keeps a variable of its own with that name. The port has none. | Nothing: `args` is an ordinary parameter name. |
| A view variable named `$args` | PHP hides it inside every captured block and fails when the block prints it. The port keeps it visible. | Nothing: the block reads the view's `args`. |
| An object the block reads, changed after the definition | PHP shares the object by handle, so the change shows. The port copies the binding, as it does for an array. | Define the block after the last change, or pass the value as a parameter. |
| A closure that reaches itself through a shared object | The port has no shared objects, so the body stops when it calls the name it does not have. Every other chain of calls ends at oxblade's view depth limit. | Iterate, or pass the block as a parameter. |
| `@section`, `@parent` or `@fragment` inside the captured block | A compile error at the directive: a captured body renders in a renderer of its own, without sections. Sections defined by a view included from the body do not reach the enclosing view. | Define the section outside the block, or pass the content as an argument. |
| PHP code inside the body | The body runs as Rust Blade only. | Rewrite the PHP as `@code` or a helper. |
| `@capture($parts['a'], $n)`, `@capture($list[], $n)` or an object property as the target | The target is a name. | Capture into a name, then build the map or the list with `@let`. |

## Traps

- **A camelCase target becomes snake_case.** The migrator renames variables to snake_case everywhere, the opener's target and parameters and the call included.
- **A default is not shared with the scope.** It is evaluated on each call, so a default that calls a helper runs as often as the block is called.
- **A loop captures its last iteration.** A block defined inside `@foreach` and called after the loop sees the last item and the last loop state. Call it inside the loop, or pass the item as a parameter.
- **Whitespace is part of the output.** PHP's compiled directive adds indentation around every call. The port writes the same bytes, so a template does not change when it moves. [Troubleshooting](troubleshooting.md#unexpected-whitespace-around-the-block) says what to do when you want it gone.
- **Two closers on one line follow Blade's compiler rule.** In `@endcapture@endcapture` the second `@` follows a word character, so Blade's discovery pass skips it. The compiler then replaces it in place of the next `@endcapture` it discovered, and that one stays literal text. The port keeps Laravel's behaviour. Write each directive on its own line.
