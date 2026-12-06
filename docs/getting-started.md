# Getting started

This page says what oxblade-capture is for, what exists today, and what has to happen before a template can use `@capture`.

## What the package is for

`@capture` stores the block that follows it in a variable, and `@endcapture` closes the block. Calling the
variable renders the block with the arguments you pass and returns HTML. The block sees the variables that
were in scope where it was captured. The syntax below is the planned one; it does not work yet.

```blade
@capture(hello, name, greeting = 'Hello')
    {{ greeting }}, {{ name }}!
@endcapture

{{ hello('world') }}
{{ hello('team', 'Yo') }}
```

The second call is meant to print `Yo, team!`, with the same bytes as the PHP package on Laravel 13, including
the whitespace its compiled code adds around the body.

## What is ready

- The PHP oracle: 96 cases in `conformance/cases`. Each has the template for Laravel, the bytes Laravel
  produced or the class of the error it raised, and, for 87 of them, the same template in Rust Blade. The
  other nine use PHP syntax with no Rust Blade form.
- The coverage matrix: 51 abilities of the PHP package in `parity.toml`. 39 are planned, 12 are recorded
  differences with their reasons, and none is covered, because nothing is implemented.

## What is missing

oxblade cannot yet compile a block into a callable value. The design is accepted
([bowerbird-si/oxblade#56](https://github.com/bowerbird-si/oxblade/issues/56)) and the engine work is
scheduled for oxblade 0.3.4. Until it ships, the crate has no directive, is not on crates.io, and cannot be
installed. The README's installation section gets the Cargo line and the registration code on that day.
