<?php
declare(strict_types=1);

/**
 * RasgaPDF PHP binding via the native C-ABI (issue #12).
 *
 * Requires PHP >= 7.4 with ext-ffi enabled (ffi.enable=1 or "preload"
 * with this file preloaded; for CLI, -d ffi.enable=1 works).
 *
 * The native library (librasgapdf.so / rasgapdf.dll / librasgapdf.dylib)
 * is located via, in order: the RASGAPDF_LIB environment variable, the
 * repository build output (../../target/release), next to this file,
 * and finally the system loader path.
 *
 * C-ABI mapping (include/rasgapdf.h):
 *   parsePdf()    -> rasgapdf_parse_file
 *   parseRaw()    -> rasgapdf_parse_raw
 *   extractText() -> rasgapdf_extract_text_bytes
 *   version()     -> rasgapdf_version
 * Every returned string is freed with rasgapdf_free_string.
 */
final class RasgaPdf
{
    private FFI $ffi;

    public function __construct(?string $libraryPath = null)
    {
        if (!extension_loaded('ffi')) {
            throw new RuntimeException('ext-ffi is required (PHP >= 7.4)');
        }
        $this->ffi = FFI::cdef(
            <<<'CDEF'
            char* rasgapdf_parse_file(const char* path_ptr);
            char* rasgapdf_parse_raw(const char* path_ptr);
            char* rasgapdf_extract_text_bytes(const unsigned char* bytes_ptr, size_t len);
            void rasgapdf_free_string(char* ptr);
            const char* rasgapdf_version(void);
            CDEF,
            $libraryPath ?? self::findLibrary()
        );
    }

    private static function findLibrary(): string
    {
        $names = match (PHP_OS_FAMILY) {
            'Windows' => ['rasgapdf.dll'],
            'Darwin' => ['librasgapdf.dylib'],
            default => ['librasgapdf.so'],
        };
        $candidates = [];
        $env = getenv('RASGAPDF_LIB');
        if ($env !== false && $env !== '') {
            $candidates[] = $env;
        }
        foreach ($names as $name) {
            $candidates[] = __DIR__ . '/../../target/release/' . $name;
            $candidates[] = __DIR__ . '/' . $name;
            $candidates[] = $name; // system loader
        }
        foreach ($candidates as $candidate) {
            if (str_contains($candidate, '/') && !file_exists($candidate)) {
                continue;
            }
            return $candidate;
        }
        return $names[0];
    }

    private function takeString(?FFI\CData $ptr): string
    {
        if ($ptr === null) {
            throw new RuntimeException('Null pointer returned from native rasgapdf library');
        }
        try {
            return FFI::string($ptr);
        } finally {
            $this->ffi->rasgapdf_free_string($ptr);
        }
    }

    /** @return array<string,mixed> Structured spatial document (blocks, tables, bboxes). */
    public function parsePdf(string $path): array
    {
        if (!file_exists($path)) {
            throw new InvalidArgumentException("PDF file not found: $path");
        }
        $json = $this->takeString($this->ffi->rasgapdf_parse_file($path));
        return self::decodeJson($json);
    }

    /** @return array<string,mixed> Flat X/Y span list. */
    public function parseRaw(string $path): array
    {
        if (!file_exists($path)) {
            throw new InvalidArgumentException("PDF file not found: $path");
        }
        $json = $this->takeString($this->ffi->rasgapdf_parse_raw($path));
        return self::decodeJson($json);
    }

    /** Plain text in natural reading order, from a path or raw PDF bytes. */
    public function extractText(string $pathOrBytes): string
    {
        $bytes = file_exists($pathOrBytes)
            ? (string) file_get_contents($pathOrBytes)
            : $pathOrBytes;
        $len = strlen($bytes);
        $buffer = FFI::new("unsigned char[$len]");
        FFI::memcpy($buffer, $bytes, $len);
        return $this->takeString(
            $this->ffi->rasgapdf_extract_text_bytes($buffer, $len)
        );
    }

    public function version(): string
    {
        // const char* is converted to a PHP string by ext-ffi.
        return $this->ffi->rasgapdf_version();
    }

    /** @return array<string,mixed> */
    private static function decodeJson(string $json): array
    {
        $decoded = json_decode($json, true, 512, JSON_THROW_ON_ERROR);
        if (is_array($decoded) && isset($decoded['error'])) {
            throw new RuntimeException('RasgaPDF Error: ' . ($decoded['message'] ?? 'unknown'));
        }
        return $decoded;
    }
}
