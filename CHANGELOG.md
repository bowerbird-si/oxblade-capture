# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.5.0] - 2026-12-27

Requires `oxblade` 0.9 (was 0.8) and `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `oxblade` 0.9 (was 0.8) and `laravel-rust` 0.7 (was 0.5).

### Migration from 0.4
Update your dependencies in `Cargo.toml`.
Before:

```toml
[dependencies]
oxblade = "0.8"
laravel-rust = "0.5"
oxblade-capture = "0.4"
```

After:

```toml
[dependencies]
oxblade = "0.9"
laravel-rust = "0.7"
oxblade-capture = "0.5"
```

## [0.4.0] - 2026-12-23

Requires `oxblade` 0.8 (was 0.7) and `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `oxblade` 0.8 (was 0.7) and `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The install commands and requirement lines in the README and the guides name the current versions.

### Migration from 0.2

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
oxblade = "0.7"
laravel-rust = "0.4"
oxblade-capture = "0.3"
```

After:

```toml
[dependencies]
oxblade = "0.8"
laravel-rust = "0.5"
oxblade-capture = "0.4"
```

## [0.3.0] - 2026-12-17

Requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Migration from 0.2

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
oxblade = "0.6"
laravel-rust = "0.3"
oxblade-capture = "0.2"
```

After:

```toml
[dependencies]
oxblade = "0.7"
laravel-rust = "0.4"
oxblade-capture = "0.3"
```


## [0.2.1] - 2026-12-12

### Fixed

- Duplicate parameter checks use a hash set and preserve the first duplicate diagnostic.
- Added Rust tests for documented PHP differences and enabled dependency checks for all features.

## [0.2.0] - 2026-12-11

Requires `oxblade` 0.6, and with the `laravel` feature requires `oxblade-laravel` 0.6 and `laravel-rust` 0.3.

### Changed

- **Breaking:** requires `oxblade` 0.6, `oxblade-laravel` 0.6 and `laravel-rust` 0.3 (were 0.5, 0.5 and 0.2).

### Migration from 0.1

Update the dependencies in `Cargo.toml`. Keep any existing feature flags (such as `features = ["laravel"]`):

Before

```toml
[dependencies]
oxblade = "0.5"
oxblade-capture = "0.1"
```

After

```toml
[dependencies]
oxblade = "0.6"
oxblade-capture = "0.2"
```

Applications using the `laravel` feature must also upgrade `laravel-rust` to `0.3` and `oxblade-laravel` to `0.6`. No changes to directive registration, templates or `CaptureServiceProvider` are needed.

## [0.1.0] - 2026-12-10

### Added

- The package scaffold.
- The PHP parity oracle: 96 cases with the bytes or the error class Laravel 13.45 produces
  through the PHP package, generated in the pinned PHP image, and the coverage matrix of every
  upstream ability.
- `@capture` and `@endcapture` for oxblade: `oxblade_capture::extend` registers the pair on an
  environment builder. A block keeps the variables that were visible where it was defined, takes
  arguments with defaults, and returns trusted HTML, with the whitespace PHP's compiled directive
  writes.
- `oxblade_capture::laravel::CaptureServiceProvider`, behind the `laravel` feature, which
  registers the pair in a Laravel for Rust application.
- A conformance suite: every case that has a Rust Blade template renders through the package and
  is compared with PHP's bytes, or with the port's recorded result where the two differ.
