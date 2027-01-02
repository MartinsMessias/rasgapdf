<?php
declare(strict_types=1);

/** Smoke test: php -d ffi.enable=1 bindings/php/test.php [PDF] */

require __DIR__ . '/RasgaPdf.php';

$pdf = $argv[1] ?? __DIR__ . '/../../tests/fixtures/mixed.pdf';
$rasga = new RasgaPdf();

echo 'version: ' . $rasga->version() . PHP_EOL;

$doc = $rasga->parsePdf($pdf);
echo 'parsePdf pages: ' . $doc['total_pages'] . PHP_EOL;
assert($doc['total_pages'] >= 1);

$raw = $rasga->parseRaw($pdf);
echo 'parseRaw spans: ' . $raw['total_spans'] . PHP_EOL;
assert($raw['total_spans'] >= 1);

$text = $rasga->extractText($pdf);
echo 'extractText: ' . trim(strtok($text, "\n")) . PHP_EOL;
assert(str_contains($text, 'Hello RasgaPDF'));

echo "PHP binding OK\n";
