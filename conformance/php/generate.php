<?php

declare(strict_types=1);

/**
 * Conformance fixture generator for oxblade-capture.
 *
 * Runs every case in ../cases/<group>/<id>/ through the pinned ryangjchandler/blade-capture-directive and
 * Laravel, one PHP process per case, and writes ../fixtures/<group>.json: what PHP rendered, or the error it
 * raised. Nothing is normalised or corrected: the fixtures are what PHP did.
 */

require __DIR__ . '/vendor/autoload.php';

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
    $process = proc_open(
        [PHP_BINARY, __DIR__ . '/render.php', $caseDir],
        [1 => ['pipe', 'w'], 2 => ['pipe', 'w']],
        $pipes,
    );
    $stdout = stream_get_contents($pipes[1]);
    $stderr = stream_get_contents($pipes[2]);
    $exit = proc_close($process);

    $result = json_decode($stdout, true);
    if (is_array($result) && isset($result['status'], $result['warnings'], $result['out'])) {
        if ($result['status'] === 'ok') {
            return ['id' => $id, 'html' => $result['out']];
        }

        return error($id, $result['status'], $result['warnings']);
    }

    // The process died on a fatal error. Laravel's console handler prints a block that starts with
    // "In <file> line <n>:" and names the error on its next line; without Laravel, PHP prints
    // "PHP Fatal error: <message> in <file> on line <n>".
    $lines = explode("\n", $stderr . "\n" . $stdout);
    foreach ($lines as $index => $line) {
        if (str_starts_with($line, 'Fixture setup failed')) {
            fwrite(STDERR, "{$id}: {$line}\n");
            exit(2);
        }
        if (preg_match('/^In \S+ line \d+:/', $line)) {
            for ($next = $index + 1; $next < count($lines); $next++) {
                if (trim($lines[$next]) !== '') {
                    return error($id, 'FatalError: '.trim($lines[$next]), []);
                }
            }
        }
        if (preg_match('/^(?:PHP )?(?:Fatal error|Parse error):\s*(.*?)\s*(?:in \S+ on line \d+)?$/u', $line, $match)
            && $match[1] !== '') {
            return error($id, 'FatalError: '.$match[1], []);
        }
    }

    fwrite(STDERR, "{$id}: the PHP oracle stopped without a result (exit {$exit})\n");
    fwrite(STDERR, $stderr);
    exit(2);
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
