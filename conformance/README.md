# Conformance

PHP is the oracle. The pinned PHP project in `php/` runs every case in `cases/` through
ryangjchandler/blade-capture-directive v1.1.1 and Laravel 13.45, and writes what it observed to
`fixtures/`. The Rust tests compare the package's output with those fixtures.

```text
conformance/
├── cases/<group>/<id>/       one case per behaviour, with a stable id
│   ├── template.blade.php        the template Laravel renders
│   ├── template.blade.html       the same template in Rust Blade, unless the case is PHP-only
│   ├── data.json                 the view data, shared by both templates (optional)
│   ├── views/                    partials, layouts and components the template includes, as pairs (optional)
│   ├── expect.json               {"error": "<class>"}: PHP must fail with this class (optional)
│   ├── rust-expectation.json     how the Rust test compares when not by bytes (optional)
│   └── php-only.txt              marks a PHP syntax with no Rust Blade form
├── php/                      the Composer project that pins the package and Laravel
├── fixtures/<group>.json     what PHP produced, one entry per case, with provenance
└── generate.sh               the regeneration command named in parity.toml
```

Regenerate in the pinned image (`[environment] image` in `parity.toml`), then compare:

```sh
scripts/kit parity regenerate
scripts/kit parity check     # fails if the committed fixtures differ from what PHP produces
```

Never edit a fixture by hand. The php-parity skill describes cases, diffs and differences from PHP.

## What a fixture entry holds

One entry per case, in `id` order:

- `html`: the bytes Laravel rendered, after Blade's usual left trim of the view. Nothing is normalised.
  The directive's own compiled code adds whitespace around the body; it is part of the bytes.
- `error`, `message` and `warnings`: Laravel stopped. `error` is the exception class, or `FatalError`
  when PHP stopped on a compile error of the view. The compiled view's path and file name differ per
  run; both are replaced by `<compiled>` and `<view>`.

A case with `expect.json` must fail with that class, and a case without it must render. The regeneration
stops when PHP does something else, so an unexpected exception can never become a fixture.

Each case runs in its own PHP process with a time limit, so a fatal error in one case cannot stop the
run and a hang cannot block it. The oracle passes PHP warnings to Laravel's handler, which turns them
into exceptions as it does for a request.

## Case count

`[fixtures] count` in `parity.toml` is the number of case directories under `cases/`.

## How the Rust tests compare

A case without `rust-expectation.json` is compared byte for byte with PHP's `html`. The other two modes
are for cases where PHP and the port do not agree:

- `{"mode": "error", "phase": "compile" | "render", "contains": "..."}`: the port fails at that phase
  with a diagnostic that contains the text. The text is specific to the failure, so an unrelated error
  cannot pass.
- `{"mode": "difference", "html": "..."}`: the port renders exactly these bytes, which differ from
  PHP's on purpose. `parity.toml` lists the case under a `diverged` ability.

A PHP error case with a Rust template has a `rust-expectation.json` in one of the first two forms, so
every Rust template has a declared outcome.

## PHP-only cases

Nine cases have no Rust Blade template: named arguments, a variadic parameter, type declarations and
by-reference parameters exist only in PHP, one uses PHP constants in default values, one uses object
targets, and one recurses through a shared object. `parity.toml` lists each under a `diverged` ability
with the reason.

## Divergences

A case can have both templates and still be listed under a `diverged` ability: PHP's bytes stay the
evidence for what PHP does, and the Rust test asserts the port's documented behaviour instead. This
covers a parameter or a view variable named `args`, a non-name target, sections and fragments inside a
captured body, defaults that PHP rejects, shared objects in the snapshot, and recursion.
