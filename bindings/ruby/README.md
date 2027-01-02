# RasgaPDF for Ruby

Ruby FFI binding over the native RasgaPDF C-ABI (`include/rasgapdf.h`),
using the [`ffi`](https://github.com/ffi/ffi) gem.

## Requirements

- Ruby >= 3.0 and the `ffi` gem (`gem install ffi`).
- The native library: `librasgapdf.so` (Linux), `rasgapdf.dll` (Windows)
  or `librasgapdf.dylib` (macOS). Build it with `cargo build --release`
  at the repository root, or point `RASGAPDF_LIB` at an existing build.

## Usage

```ruby
require_relative "bindings/ruby/lib/rasgapdf"

puts Rasgapdf.version

doc  = Rasgapdf.parse_pdf("sample.pdf")    # structured: blocks, tables, bboxes
raw  = Rasgapdf.parse_raw("sample.pdf")    # flat X/Y span list
text = Rasgapdf.extract_text("sample.pdf") # plain text, reading order
```

## Test

```bash
cargo build --release
ruby bindings/ruby/test_rasgapdf.rb
```
