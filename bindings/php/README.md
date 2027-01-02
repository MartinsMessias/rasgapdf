# RasgaPDF for PHP

PHP FFI binding over the native RasgaPDF C-ABI (`include/rasgapdf.h`).

## Requirements

- PHP >= 7.4 with **ext-ffi** enabled (`php -d ffi.enable=1 your-script.php`,
  or `ffi.enable=1` / preload in `php.ini` for production).
- The native library: `librasgapdf.so` (Linux), `rasgapdf.dll` (Windows)
  or `librasgapdf.dylib` (macOS). Build it with `cargo build --release`
  at the repository root, or point `RASGAPDF_LIB` at an existing build.

## Usage

```php
<?php
require 'bindings/php/RasgaPdf.php';

$rasga = new RasgaPdf();
echo $rasga->version(), PHP_EOL;

$doc = $rasga->parsePdf('sample.pdf');   // structured: blocks, tables, bboxes
$raw = $rasga->parseRaw('sample.pdf');   // flat X/Y span list
$text = $rasga->extractText('sample.pdf'); // plain text, reading order
```

## Test

```bash
cargo build --release
php -d ffi.enable=1 bindings/php/test.php
```
