# frozen_string_literal: true

# RasgaPDF Ruby binding via the native C-ABI (issue #11).
#
# Requires the `ffi` gem. The native library
# (librasgapdf.so / rasgapdf.dll / librasgapdf.dylib) is located via,
# in order: the RASGAPDF_LIB environment variable, the repository build
# output (../../target/release), next to this file, and finally the
# system loader path.
#
# C-ABI mapping (include/rasgapdf.h):
#   Rasgapdf.parse_pdf    -> rasgapdf_parse_file
#   Rasgapdf.parse_raw    -> rasgapdf_parse_raw
#   Rasgapdf.extract_text -> rasgapdf_extract_text_bytes
#   Rasgapdf.version      -> rasgapdf_version
# Every returned string is freed with rasgapdf_free_string.

require "ffi"
require "json"

module Rasgapdf
  extend FFI::Library

  LIB_NAMES = case RbConfig::CONFIG["host_os"]
              when /mswin|mingw/ then ["rasgapdf.dll"]
              when /darwin/ then ["librasgapdf.dylib"]
              else ["librasgapdf.so"]
              end.freeze

  def self.find_library
    candidates = []
    candidates << ENV["RASGAPDF_LIB"] if ENV["RASGAPDF_LIB"] && !ENV["RASGAPDF_LIB"].empty?
    LIB_NAMES.each do |name|
      candidates << File.expand_path("../../../target/release/#{name}", __dir__)
      candidates << File.expand_path("../#{name}", __dir__)
      candidates << name # system loader
    end
    candidates.find { |c| !c.include?("/") || File.exist?(c) } || LIB_NAMES.first
  end

  ffi_lib find_library

  attach_function :rasgapdf_parse_file, [:string], :pointer
  attach_function :rasgapdf_parse_raw, [:string], :pointer
  attach_function :rasgapdf_extract_text_bytes, [:pointer, :size_t], :pointer
  attach_function :rasgapdf_free_string, [:pointer], :void
  attach_function :rasgapdf_version, [], :string

  class Error < StandardError; end

  def self.take_string(ptr)
    raise Error, "Null pointer returned from native rasgapdf library" if ptr.null?

    begin
      ptr.read_string
    ensure
      rasgapdf_free_string(ptr)
    end
  end
  private_class_method :take_string

  def self.decode_json(json)
    decoded = JSON.parse(json)
    raise Error, "RasgaPDF Error: #{decoded["message"]}" if decoded.is_a?(Hash) && decoded["error"]

    decoded
  end
  private_class_method :decode_json

  # Structured spatial document (blocks, tables, bboxes) as a Hash.
  def self.parse_pdf(path)
    raise Errno::ENOENT, "PDF file not found: #{path}" unless File.exist?(path)

    decode_json(take_string(rasgapdf_parse_file(path)))
  end

  # Flat X/Y span list as a Hash.
  def self.parse_raw(path)
    raise Errno::ENOENT, "PDF file not found: #{path}" unless File.exist?(path)

    decode_json(take_string(rasgapdf_parse_raw(path)))
  end

  # Plain text in natural reading order, from a path or raw PDF bytes.
  def self.extract_text(path_or_bytes)
    bytes = File.exist?(path_or_bytes) ? File.binread(path_or_bytes) : path_or_bytes
    buffer = FFI::MemoryPointer.new(:uchar, bytes.bytesize)
    buffer.put_bytes(0, bytes)
    take_string(rasgapdf_extract_text_bytes(buffer, bytes.bytesize))
  end

  def self.version
    rasgapdf_version
  end
end
