<?php

declare(strict_types=1);

/**
 * Renders one case with Laravel and ryangjchandler/blade-capture-directive. generate.php runs each case in
 * its own PHP process, so a fatal error in one case cannot stop the run.
 *
 * Usage: php render.php CASE_DIRECTORY
 *
 * Writes one JSON line to stdout: {"status": "ok", "warnings": [], "out": "<html>"} or
 * {"status": "<ExceptionClass>: <message>", "warnings": [], "out": ""}. A PHP fatal error, such as a
 * compile error in the view, is reported by the shutdown function below with the class FatalError.
 */

use Illuminate\Contracts\Console\Kernel;
use Illuminate\Contracts\Debug\ExceptionHandler;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Exceptions\Handler;
use Illuminate\Support\Facades\Blade;
use Illuminate\View\ViewException;

$case = $argc === 2 ? realpath($argv[1]) : false;
if ($case === false || ! is_dir($case) || ! is_file($case.'/template.blade.php')) {
    fwrite(STDERR, "Usage: php render.php CASE_DIRECTORY\n");
    exit(2);
}

require __DIR__.'/vendor/autoload.php';

date_default_timezone_set('UTC');
setlocale(LC_ALL, 'C');
ini_set('precision', '14');
ini_set('serialize_precision', '-1');
ini_set('display_errors', 'stderr');
ini_set('log_errors', '0');
error_reporting(E_ALL);
set_time_limit(60);

// Every compiled view goes to a directory that is removed afterwards. Bootstrap and storage paths point
// there too, because the package's service provider boots during bootstrap and reads `view.compiled`.
$compiled = sys_get_temp_dir().'/oxblade-capture-'.bin2hex(random_bytes(6));
foreach (['/cache', '/storage/framework/views', '/storage/framework/cache/data', '/storage/logs'] as $sub) {
    mkdir($compiled.$sub, 0700, true);
}
$remove = static function () use ($compiled): void {
    if (! is_dir($compiled)) {
        return;
    }
    $items = new RecursiveIteratorIterator(
        new RecursiveDirectoryIterator($compiled, FilesystemIterator::SKIP_DOTS),
        RecursiveIteratorIterator::CHILD_FIRST,
    );
    foreach ($items as $item) {
        $item->isDir() ? rmdir($item->getPathname()) : unlink($item->getPathname());
    }
    rmdir($compiled);
};
register_shutdown_function($remove);

// The compiled view's path and file name are random per run; keep them out of the fixtures.
$clean = static fn (string $text): string => preg_replace(
    '#<view>/storage/framework/views/[0-9a-f]{32}\.php#',
    '<compiled>',
    str_replace($compiled, '<view>', $text),
);
$report = static function (string $status, array $warnings, string $html) use ($clean): void {
    echo json_encode([
        'status' => $clean($status),
        'warnings' => array_map($clean, $warnings),
        'out' => $html,
    ], JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
};

// A fatal error cannot be caught. This function runs before Laravel's own shutdown handler, which would
// print a block for people instead, and reports the error as a result like any other.
register_shutdown_function(static function () use ($report): void {
    $error = error_get_last();
    if ($error === null || ! in_array($error['type'], [E_ERROR, E_CORE_ERROR, E_COMPILE_ERROR, E_PARSE, E_USER_ERROR], true)) {
        return;
    }
    $report('FatalError: '.$error['message'], [], '');
    exit(0);
});

try {
    $app = Application::configure(basePath: __DIR__)->create();
    $app->useBootstrapPath($compiled);
    $app->useStoragePath($compiled.'/storage');
    $app->singleton(ExceptionHandler::class, static fn ($app) => new Handler($app));
    $app->make(Kernel::class)->bootstrap();
    config([
        'app.debug' => false,
        'app.locale' => 'en',
        'app.timezone' => 'UTC',
        'session.driver' => 'array',
        'view.paths' => [],
        'view.compiled' => $compiled.'/storage/framework/views',
    ]);
    $app->setLocale('en');

    $data = is_file($case.'/data.json')
        ? json_decode((string) file_get_contents($case.'/data.json'), true, 512, JSON_THROW_ON_ERROR)
        : [];
    if (! is_array($data)) {
        throw new InvalidArgumentException('data.json must hold a JSON object');
    }
    // Partials, layouts and anonymous components the template includes, in a view directory of their own.
    if (is_dir($case.'/views')) {
        config(['view.paths' => [$case.'/views']]);
    }
} catch (Throwable $error) {
    fwrite(STDERR, 'Fixture setup failed: '.get_class($error).': '.$error->getMessage()."\n");
    exit(2);
}

$warnings = [];
$previous = set_error_handler(static function (int $level, string $message, string $file, int $line) use (&$warnings, &$previous): mixed {
    $warnings[] = $message;

    // Laravel's own handler turns a warning into an ErrorException, as it does for a real request.
    return $previous === null ? false : $previous($level, $message, $file, $line);
});

$status = 'ok';
$html = '';
try {
    $html = Blade::render((string) file_get_contents($case.'/template.blade.php'), $data, deleteCachedView: true);
} catch (Throwable $error) {
    while ($error instanceof ViewException && $error->getPrevious() !== null) {
        $error = $error->getPrevious();
    }
    $status = get_class($error).': '.$error->getMessage();
} finally {
    restore_error_handler();
}

$report($status, $warnings, $html);
