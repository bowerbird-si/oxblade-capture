# oxblade-capture

Store a Blade block in a variable with `@capture` and call it later with arguments as an inline partial in oxblade.

Rust port of [`ryangjchandler/blade-capture-directive`](https://github.com/ryangjchandler/blade-capture-directive) for [oxblade](https://oss.bowerbird.si/oxblade/), with the bytes PHP renders as the reference. Community package, not affiliated with Laravel.

## Start

| If you want to… | Read |
| --- | --- |
| Install the crate, register `@capture` and render a first block | [Getting started](getting-started.md) |

## Cookbook

| If you want to… | Read |
| --- | --- |
| Build list rows, badges with defaults, maps of partials or blocks for another view | [Cookbook](cookbook.md) |

## Reference

| If you want to… | Read |
| --- | --- |
| Diagnose compile errors, scope traps and whitespace around captured blocks | [Troubleshooting](troubleshooting.md) |
| Review escaping, trusted HTML scope and render budget bounds | [Security](security.md) |

## Migrating

| If you want to… | Read |
| --- | --- |
| Move templates and migrator config from `ryangjchandler/blade-capture-directive` | [Migrating from PHP](migrating-from-php.md) |
