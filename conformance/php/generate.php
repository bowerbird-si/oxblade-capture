<?php

declare(strict_types=1);

/**
 * Conformance fixture generator for oxblade-capture.
 *
 * Runs every case in ../cases/<group>/<id>/ through the pinned ryangjchandler/blade-capture-directive and
 * Laravel, one PHP process per case, and writes ../fixtures/<group>.json: what PHP rendered, or the error it
 * raised. Nothing is normalised or corrected: the fixtures are what PHP did.
 *
 * A case that must fail says so in expect.json, as {"error": "<ExceptionClass>"}. The run stops when PHP
 * fails without that file, fails with another class, or succeeds although one is there.
 */

require __DIR__ . '/vendor/autoload.php';

const TIMEOUT_SECONDS = 120;

$casesDir = dirname(__DIR__) . '/cases';
$outDir = dirname(__DIR__) . '/fixtures';
@mkdir($outDir, 0o755, true);

// Only the Composer packages that shape the output.
$keyPackages = [
    'laravel/framework',
    'ryangjchandler/blade-capture-directive',
    'spatie/laravel-package-tools',
];
$installed = json_decode((string) file_get_contents(__DIR__ . '/vendor/composer/installed.json'), true, flags: JSON_THROW_ON_ERROR);
$versions = [];
foreach ($installed['packages'] ?? $installed as $package) {
    $versions[$package['name']] = $package['version'];
}
$packages = [];
foreach ($keyPackages as $name) {
    if (! isset($versions[$name])) {
        fwrite(STDERR, "The lock file has no {$name}\n");
        exit(2);
    }
    $packages[$name] = $versions[$name];
}

$encode = static fn (array $value): string => json_encode(
    $value,
    JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR,
) . "\n";

foreach (glob($casesDir . '/*', GLOB_ONLYDIR) ?: [] as $groupDir) {
    $group = basename($groupDir);
    $cases = [];
    foreach (glob($groupDir . '/*', GLOB_ONLYDIR) ?: [] as $caseDir) {
        $cases[] = render(basename($caseDir), $caseDir);
    }
    if ($cases === []) {
        fwrite(STDERR, "The group {$group} has no cases\n");
        exit(2);
    }
    $fixture = [
        'generated_by' => [
            'generator' => 'conformance/php/generate.php',
            'php' => PHP_VERSION,
            'packages' => $packages,
        ],
        'group' => $group,
        'cases' => $cases,
    ];
    file_put_contents("{$outDir}/{$group}.json", $encode($fixture));
    printf("%s: %d cases\n", $group, count($cases));
}

/**
 * Renders one case in its own process and returns its fixture entry.
 *
 * `html` is what Laravel rendered. `error` is the exception class Laravel raised, or `FatalError` when PHP
 * stopped on a compile error of the view; `message` and `warnings` help a reader and are not compared.
 */
function render(string $id, string $caseDir): array
{
    [$stdout, $stderr, $exit] = run([PHP_BINARY, __DIR__ . '/render.php', $caseDir]);
    $lines = explode("\n", $stderr . "\n" . $stdout);
    foreach ($lines as $line) {
        if (str_starts_with($line, 'Fixture setup failed')) {
            fail($id, $line);
        }
    }

    $result = json_decode($stdout, true);
    if (is_array($result) && isset($result['status'], $result['warnings'], $result['out'])) {
        $entry = $result['status'] === 'ok'
            ? ['id' => $id, 'html' => $result['out']]
            : error($id, $result['status'], $result['warnings']);
    } else {
        // The process died without its result: read PHP's own one-line report.
        foreach ($lines as $line) {
            if (preg_match('/^(?:PHP )?(?:Fatal error|Parse error):\s*(.*?)\s*(?:in \S+ on line \d+)?$/u', $line, $match)
                && $match[1] !== '') {
                return checked($id, $caseDir, error($id, 'FatalError: '.$match[1], []));
            }
        }
        fail($id, "the PHP oracle stopped without a result (exit {$exit})\n".rtrim($stderr));
    }

    return checked($id, $caseDir, $entry);
}

/** A result is evidence only when it is what the case says PHP does. */
function checked(string $id, string $caseDir, array $entry): array
{
    $file = $caseDir.'/expect.json';
    $expected = is_file($file) ? (json_decode((string) file_get_contents($file), true, flags: JSON_THROW_ON_ERROR)['error'] ?? null) : null;
    $actual = $entry['error'] ?? null;
    if ($expected !== $actual) {
        fail($id, sprintf('PHP %s, the case expects %s', $actual === null ? 'rendered' : "raised {$actual}", $expected ?? 'output'));
    }

    return $entry;
}

/**
 * Runs a command to the end and returns its stdout, stderr and exit code.
 *
 * Both pipes are drained while either is open, so a process that writes a lot to one cannot block on the
 * other, and the run stops with an error when the process does not finish in time.
 *
 * @param list<string> $command
 * @return array{0: string, 1: string, 2: int}
 */
function run(array $command): array
{
    $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes);
    if (! is_resource($process)) {
        throw new RuntimeException('cannot start PHP');
    }
    stream_set_blocking($pipes[1], false);
    stream_set_blocking($pipes[2], false);
    $stdout = '';
    $stderr = '';
    $deadline = microtime(true) + TIMEOUT_SECONDS;
    $open = [1 => $pipes[1], 2 => $pipes[2]];
    do {
        $read = array_values($open);
        $write = null;
        $except = null;
        $changed = stream_select($read, $write, $except, 1, 0);
        if ($changed === false) {
            break;
        }
        foreach ($read as $stream) {
            $chunk = stream_get_contents($stream);
            if ($chunk === false || ($chunk === '' && feof($stream))) {
                fclose($stream);
                unset($open[array_search($stream, $open, true)]);
                continue;
            }
            if ($stream === $pipes[1]) {
                $stdout .= $chunk;
            } else {
                $stderr .= $chunk;
            }
        }
        $timedOut = microtime(true) > $deadline;
    } while ($open !== [] && ! $timedOut);
    if ($open !== []) {
        proc_terminate($process, 9);
        foreach ($open as $stream) {
            fclose($stream);
        }
    }
    $exit = proc_close($process);

    return [$stdout, $open !== [] ? "the PHP oracle did not finish in ".TIMEOUT_SECONDS." seconds\n".$stderr : $stderr, $exit];
}

/** @param list<string> $warnings */
function error(string $id, string $status, array $warnings): array
{
    $cut = strpos($status, ': ');
    $entry = [
        'id' => $id,
        'error' => $cut === false ? $status : substr($status, 0, $cut),
        'message' => $cut === false ? '' : substr($status, $cut + 2),
    ];
    if ($warnings !== []) {
        $entry['warnings'] = $warnings;
    }

    return $entry;
}

function fail(string $id, string $problem): never
{
    fwrite(STDERR, "{$id}: {$problem}\n");
    exit(2);
}
