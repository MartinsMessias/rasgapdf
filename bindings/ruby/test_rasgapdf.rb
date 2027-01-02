# frozen_string_literal: true

# Smoke test: ruby bindings/ruby/test_rasgapdf.rb [PDF]

require_relative "lib/rasgapdf"

pdf = ARGV[0] || File.expand_path("../../tests/fixtures/mixed.pdf", __dir__)

puts "version: #{Rasgapdf.version}"

doc = Rasgapdf.parse_pdf(pdf)
puts "parse_pdf pages: #{doc["total_pages"]}"
raise "expected >= 1 page" unless doc["total_pages"] >= 1

raw = Rasgapdf.parse_raw(pdf)
puts "parse_raw spans: #{raw["total_spans"]}"
raise "expected >= 1 span" unless raw["total_spans"] >= 1

text = Rasgapdf.extract_text(pdf)
puts "extract_text: #{text.lines.first.strip}"
raise "expected fixture text" unless text.include?("Hello RasgaPDF")

puts "Ruby binding OK"
