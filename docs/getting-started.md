# Getting started

Register the directive on an oxblade environment, write a block with `@capture`, and call it by name wherever the template needs it.

## Prerequisites

- An application that renders templates with [oxblade](https://oss.bowerbird.si/oxblade/).
- An oxblade version with template closures. Until the release that includes them is on crates.io, the dependency points at the engine's repository.

## Install

```toml
[dependencies]
oxblade = { git = "https://github.com/bowerbird-si/oxblade", rev = "d02cc3a87d86318ad6befe1d4fe70a0e83ad4b88" }
oxblade-capture = { git = "https://github.com/bowerbird-si/oxblade-capture" }
```

## A first capture

`oxblade_capture::extend` registers `@capture` and `@endcapture` on an environment builder. This program is the crate's quick start; CI builds and runs it.

```rust
use oxblade::engine::Environment;
use oxblade::loader::MemoryLoader;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let engine = oxblade_capture::extend(Environment::builder(MemoryLoader::new()))?.build();
    let html = engine.render_str(
        concat!(
            "@capture(hello, name, greeting = 'Hello')\n",
            "    {{ greeting }}, {{ name }}!\n",
            "@endcapture\n",
            "{{ hello('world') }}\n",
        ),
        Default::default(),
    )?;
    assert_eq!(html, "Hello, world!\n\n            \n");
    println!("{}", html.trim_end());
    Ok(())
}
```

```text
Hello, world!
```

The assertion holds the exact bytes. After the text comes the whitespace the PHP directive's compiled code adds, which the port reproduces; the program trims it before printing.

## In a Laravel for Rust application

Enable the crate's `laravel` feature and add two providers to the application. The first registers the Blade engine, the second the directive.

```toml
[dependencies]
oxblade-capture = { git = "https://github.com/bowerbird-si/oxblade-capture", features = ["laravel"] }
```

```rust
use laravel::Application;
use oxblade_capture::laravel::CaptureServiceProvider;
use oxblade_laravel::{BladeEngine, BladeServiceProvider};

async fn boot() -> laravel::Result<()> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
            providers.add(CaptureServiceProvider);
        })
        .create();
    app.boot().await?;
    Ok(())
}
```

Laravel for Rust has no package discovery, so the provider is not picked up on its own. The PHP equivalent is `BladeCaptureDirectiveServiceProvider`, which Composer discovery registers for you.

## How a capture behaves

**The block is stored, not rendered.** Where `@capture` stands, the engine binds the name to the block and writes the directive's own whitespace. The body runs only when the name is called.

**Parameters fill from the left.** `@capture(hello, name, greeting = 'Hello')` declares two parameters, one with a default. A call passes the arguments in order: `hello('team')` uses the default, `hello('team', 'Yo')` replaces it. Every parameter up to the last one without a default is mandatory.

**The body sees the scope of the definition.** A call renders the body over a copy of the variables that were visible where the block stood: view data, variables assigned earlier and loop variables at that moment. A variable assigned later is not in the copy, and an assignment inside the body is gone when the call returns.

**Parameters shadow the scope.** A parameter with the same name as a visible variable wins inside the body.

**The result is trusted HTML.** `{{ hello('world') }}` prints the body's markup unescaped, because a call returns trusted HTML. Echoes inside the body still escape. [Security](security.md) has the details.

**The name lives until the end of the view.** A block defined inside an `@if`, a loop or `@once` can be called after it, and a layout sees the blocks its child view defined. A block defined in an included view is not visible in the view that included it. A second `@capture` with the same name replaces the first.

**The whitespace is PHP's.** PHP's compiled directive writes eight spaces before the body and a newline with twelve spaces after it, on every call, and a newline with twenty spaces where the block stands. The port writes the same bytes, so a template renders the same in both engines.

## Next

- [Cookbook](cookbook.md) for list rows, defaults, a map of partials and a block for another view.
- [Migrating from PHP](migrating-from-php.md) for the Rust Blade form of each construct and every difference.
- [Troubleshooting](troubleshooting.md) when a template fails.
