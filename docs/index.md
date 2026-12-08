# oxblade-capture

Store a block of a Blade template in a variable with `@capture`, then call it later with arguments: an inline partial that sees the variables of the place where it was defined.

Rust port of [`ryangjchandler/blade-capture-directive`](https://github.com/ryangjchandler/blade-capture-directive) for [oxblade](https://oss.bowerbird.si/oxblade/), with the bytes PHP renders as the reference. Community package, not affiliated with Laravel.

| If you want to… | Read |
| --- | --- |
| Install the package and render a first capture | [Getting started](getting-started.md) |
| Build list rows, badges, a set of partials or a block for another view | [Cookbook](cookbook.md) |
| Move a template from the PHP package | [Migrating from PHP](migrating-from-php.md) |
| Understand a diagnostic or whitespace around a block | [Troubleshooting](troubleshooting.md) |
| Know what is escaped and what is trusted | [Security](security.md) |
