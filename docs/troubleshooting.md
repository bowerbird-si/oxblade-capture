# Troubleshooting

Diagnose `@capture` syntax errors, arity and scope errors, section restrictions and PHP-compatible whitespace.

## `@capture` needs a name as its target

**Cause.** The first argument of the opener is not a name, as in `@capture(partials['a'], n)`. The target is a name in the port.

**Fix.** Capture into a plain name first, then build the map or list with `@let`:

```blade
@capture(greet, name)
    <p>Hello, {{ name }}</p>
@endcapture
@let(partials = { greet: greet })
{{ partials['greet']('world') }}
```

## `@capture` needs its target in parentheses

**Cause.** `@capture` has no parentheses. The engine hands the package the text inside them, and there is none.

**Fix.** Write `@capture(hello)`.

## `@capture` declares the parameter `x` twice, has an empty parameter, or gives the parameter `x` an empty default

**Cause.** The parameter list repeats a name, has two commas in a row, or ends a parameter with `=` and nothing after it.

**Fix.** Each parameter is `name` or `name = default`, separated by single commas. A single trailing comma is allowed.

## `x` does not follow a parameter of `@capture`

**Cause.** Text follows a parameter name that is not `= default`, as in `@capture(f, n: i64)`. Type declarations are not built.

**Fix.** Remove the type. A value of the wrong type fails in the expression that uses it.

## `@capture` does not take a closure with several parameters as a default

**Cause.** A default such as `pick = |a, b| a + b` holds a top-level comma, which separates the parameters.

**Fix.** Give the closure one parameter, or compute the value before the block and use the variable as the default.

## `expected @endcapture` or `unexpected directive @endcapture`

**Cause.** A block is never closed, or a closer stands without an opener. A closer is not recognised when it follows a word character, as in `x@endcapture`.

**Fix.** Close every block, and start each directive after whitespace or at the beginning of a line. `@endcapture@endcapture` on one line follows Blade's compiler rule, which [Migrating from PHP](migrating-from-php.md#traps) describes.

## too few arguments to `hello`: 2 required, 1 given

**Cause.** A call leaves out a parameter without a default. Every position up to the last parameter without a default is mandatory, even when earlier parameters have defaults: `@capture(f, a = 'A', b)` needs two arguments.

**Fix.** Pass the arguments in order, or give the parameter a default.

## captured block `hello` is not printed; call it: `hello()`

**Cause.** `{{ hello }}` or `{!! hello !!}` echoes the block itself. The variable holds a block, not text.

**Fix.** Call it: `{{ hello() }}`.

## unknown function `hello`

**Cause.** The name is called before its block is defined, or a body calls a block that is defined after it. The scope of a block is copied when the block runs, so later definitions are not in it. The same message appears when a body calls its own name.

**Fix.** Define a block before the first call. For two blocks that call each other, pass the other as a parameter.

## undefined variable or constant `x`

**Cause.** A body reads a variable that was not visible where its block was defined, such as one assigned after the `@capture`.

**Fix.** Assign the variable before the `@capture`, or pass it as a parameter.

## `@section`, `@yield`, `@fragment` cannot appear in a closure body

**Cause.** A captured body renders in a renderer of its own, which has no sections. Section and fragment directives inside the body are a compile error at their span.

**Fix.** Define the section outside the block, or pass its content as an argument. A view included from the body can define sections, but they do not reach the enclosing view.

## cannot register closure directive `@capture`: `@capture` is already a directive

**Cause.** `extend` is called on an engine where a directive of another kind already uses `capture` or `endcapture`.

**Fix.** Remove the other registration. Registering the pair a second time is fine and replaces the first.

## Unexpected whitespace around the block

**Cause.** PHP's compiled directive writes eight spaces before the body and a newline with twelve spaces after it, on every call, and a newline with twenty spaces where the block stands. The port writes the same bytes, so templates render the same in both engines.

**Fix.** Usually nothing: browsers collapse it. When a preformatted block needs exact bytes, strip the whitespace where you use the result, or keep preformatted text out of captured blocks. A view is left-trimmed as a whole, so the whitespace before the first block is not output.

## A block defined in a loop sees only the last item

**Cause.** The scope is copied when the block runs. After `@endforeach` the copy holds the last iteration's variables.

**Fix.** Call the block inside the loop, or take the item as a parameter, as the [cookbook's row partial](cookbook.md#a-row-partial-called-in-a-loop) does.
