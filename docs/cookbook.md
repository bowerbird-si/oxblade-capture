# Cookbook

Recipes for the jobs a captured block is made for: a partial that a list calls for every row, a partial with optional arguments, a set of partials kept in a map, and a block handed to another view.

Every template below is rendered by `tests/cookbook.rs`, which compares the bytes with the output shown here. Each recipe renders with the directive registered on the engine, as in [Getting started](getting-started.md).

## A row partial called in a loop

**Goal.** Define the markup of a list row once, then call it for every item. The partial takes the row number and the item as parameters, so it does not depend on the loop variable.

```blade
@capture(row, number, item)
    <li>{{ number }}. {{ item }}</li>
@endcapture
<ul>
@foreach (item in ['tea', 'coffee'])
    {{ row(loop.index, item) }}
@endforeach
</ul>
```

```text
<ul>
            
    <li>0. tea</li>

            
                
    <li>1. coffee</li>

            
</ul>
```

**How it works.** The call sits inside the loop, so every iteration renders the body with its own arguments. `loop.index` starts at 0, as Laravel's does. The indentation around each `<li>` is the directive's own: eight spaces before the body and a newline with twelve spaces after it, the bytes PHP's compiled directive writes too. See [Troubleshooting](troubleshooting.md#unexpected-whitespace-around-the-block) if you need it gone.

**Pitfall.** A block defined inside the loop and called after it sees the last iteration only. [The scope is copied when the block runs](getting-started.md#how-a-capture-behaves).

## A partial with a default

**Goal.** A badge whose kind falls back to a default, so most calls pass one argument and a few pass two.

```blade
@capture(badge, text, kind = 'info')
    <span class="badge badge-{{ kind }}">{{ text }}</span>
@endcapture
{{ badge('New') }}
{{ badge('Beta', 'warning') }}
```

```text
<span class="badge badge-info">New</span>

            
        
    <span class="badge badge-warning">Beta</span>

            
```

**How it works.** A parameter written `name = default` may be left out at the call. The default is a Rust Blade expression that the engine evaluates on each call, in the scope the block captured. Arguments fill the parameters from the left, so a later parameter cannot be skipped: `badge('text', kind: 'warning')` has no form. Pass the arguments in order.

**Escaping.** `{{ text }}` inside the body escapes, as anywhere else. `New` and `Beta` are plain text; markup passed to the block comes out escaped.

## Partials kept in a map

**Goal.** A small set of partials that a template picks by name.

```blade
@capture(hello, name)
    <p>Hello, {{ name }}.</p>
@endcapture
@capture(bye, name)
    <p>Goodbye, {{ name }}.</p>
@endcapture
@let(partials = { hello: hello, bye: bye })
@foreach (name in ['Ada', 'Linus'])
    {{ partials['hello'](name) }}{{ partials['bye'](name) }}
@endforeach
```

```text
<p>Hello, Ada.</p>

                    
    <p>Goodbye, Ada.</p>

            
                
    <p>Hello, Linus.</p>

                    
    <p>Goodbye, Linus.</p>

            
```

**How it works.** A captured block is a value. It can be stored in a map or a list and called through its key, and the map can hold blocks with different parameters.

**Pitfall.** The target of `@capture` is a name. `@capture(partials['hello'], name)` is a compile error: capture into a name first, then build the map with `@let`, as above.

## A block handed to another view

**Goal.** Pass a captured block to an included view, which decides where it renders.

```blade
@let(text = 'Captured blocks are values.')
@capture(heading)
    <h2>{{ text }}</h2>
@endcapture
@include('card', { heading: heading })
```

The view `card.blade.html`:

```blade
<section>
{{ heading() }}
</section>
```

```text
<section>
        
    <h2>Captured blocks are values.</h2>

            
</section>
```

**How it works.** The body keeps the variables of the place where it was defined: `text` comes from the including view, although `card` never receives it. A view included without data sees the caller's variables anyway, so `{{ heading() }}` would work there without the map; passing it explicitly shows what the view uses. A component receives the block the same way, as a prop or an attribute.

**Pitfall.** A block defined inside an included view exists there only. It is not visible in the view that included it.
