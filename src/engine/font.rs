use super::lexer::{Lexer, Token};
use std::collections::HashMap;

/// Parsed PDF Font metadata for character width calculation and Unicode mapping
#[derive(Debug, Clone)]
pub struct PdfFont {
    pub name: String,
    pub base_font: String,
    pub subtype: String,
    pub first_char: u32,
    pub last_char: u32,
    pub widths: Vec<f32>,
    pub default_width: f32,
    pub ascent: f32,
    pub descent: f32,
    pub to_unicode: HashMap<u32, String>,
    pub encoding_map: HashMap<u32, String>,
    pub cid_widths: HashMap<u32, f32>,
}

impl PdfFont {
    pub fn new(name: String) -> Self {
        Self {
            name,
            base_font: String::new(),
            subtype: "Type1".into(),
            first_char: 0,
            last_char: 255,
            widths: Vec::new(),
            default_width: 500.0,
            ascent: 0.95,
            descent: -0.25,
            to_unicode: HashMap::new(),
            encoding_map: HashMap::new(),
            cid_widths: HashMap::new(),
        }
    }

    /// Sets the base font name and updates fallback metrics accordingly
    pub fn add_cid_width_entry(&mut self, start_cid: u32, widths: &[f32]) {
        for (i, &w) in widths.iter().enumerate() {
            self.cid_widths.insert(start_cid + i as u32, w);
        }
    }

    pub fn add_cid_width_range(&mut self, start_cid: u32, end_cid: u32, width: f32) {
        if start_cid <= end_cid && (end_cid - start_cid) <= 65536 {
            for c in start_cid..=end_cid {
                self.cid_widths.insert(c, width);
            }
        }
    }

    pub fn set_base_font(&mut self, base_font: &str) {
        self.base_font = base_font.to_string();
        let lower = base_font.to_lowercase();
        let is_courier = lower.contains("courier") || lower.contains("mono");
        let is_times = lower.contains("times");
        let is_bold = lower.contains("bold") || lower.contains("black") || lower.contains("heavy");
        let is_symbol = lower.contains("symbol");
        let is_zapf = lower.contains("zapf") || lower.contains("dingbat");

        if is_symbol {
            // Adobe Symbol AFM FontBBox: -180 -293 1090 1010
            self.ascent = 1.01;
            self.descent = -0.293;
        } else if is_zapf {
            // Adobe ZapfDingbats AFM FontBBox: -1 -143 981 820
            self.ascent = 0.82;
            self.descent = -0.143;
        } else if is_courier {
            if is_bold {
                self.ascent = 1.00;
                self.descent = -0.39;
            } else {
                self.ascent = 0.93;
                self.descent = -0.32;
            }
        } else if is_times {
            if is_bold {
                self.ascent = 1.04;
                self.descent = -0.34;
            } else {
                self.ascent = 1.05;
                self.descent = -0.28;
            }
        } else {
            // Helvetica / default sans-serif
            if is_bold {
                self.ascent = 1.07;
                self.descent = -0.31;
            } else {
                self.ascent = 1.075;
                self.descent = -0.30;
            }
        }

        if self.widths.is_empty() {
            if is_courier {
                self.default_width = 600.0;
            } else {
                self.default_width = 500.0;
            }
        }
    }

    /// Calculates the normalized advance width of a character code in font units (typically 1000 units = 1 em)
    pub fn get_char_width(&self, char_code: u32) -> f32 {
        if let Some(&w) = self.cid_widths.get(&char_code) {
            return w;
        }
        if char_code >= self.first_char && char_code <= self.last_char {
            let idx = (char_code - self.first_char) as usize;
            if idx < self.widths.len() {
                return self.widths[idx];
            }
        }
        // Base 14 standard font lookup when explicit /Widths table is absent
        let lower = self.base_font.to_lowercase();
        let is_courier = lower.contains("courier") || lower.contains("mono");
        let is_times = lower.contains("times");
        let is_bold = lower.contains("bold") || lower.contains("black") || lower.contains("heavy");
        let is_symbol = lower.contains("symbol");
        let is_zapf = lower.contains("zapf") || lower.contains("dingbat");

        if char_code <= 255 {
            let idx = char_code as usize;
            let w = if is_symbol {
                SYMBOL_WIDTHS[idx]
            } else if is_zapf {
                ZAPF_DINGBATS_WIDTHS[idx]
            } else if is_courier {
                if is_bold {
                    COURIER_BOLD_WIDTHS[idx]
                } else {
                    COURIER_WIDTHS[idx]
                }
            } else if is_times {
                if is_bold {
                    TIMES_BOLD_WIDTHS[idx]
                } else {
                    TIMES_ROMAN_WIDTHS[idx]
                }
            } else if is_bold {
                HELVETICA_BOLD_WIDTHS[idx]
            } else {
                HELVETICA_WIDTHS[idx]
            };
            if w > 0.0 {
                return w;
            }
        }

        self.default_width
    }

    /// Maps Windows-1252 (WinAnsiEncoding) bytes to Unicode chars.
    /// For 0x00..=0x7F and 0xA0..=0xFF, CP-1252 is identical to Latin-1/Unicode.
    /// The range 0x80..=0x9F contains Windows-1252 specific typographical characters.
    pub fn cp1252_to_char(b: u8) -> char {
        match b {
            0x80 => '€',    // Euro sign
            0x82 => '‚',    // Single low-9 quotation mark
            0x83 => 'ƒ',    // Latin small letter f with hook
            0x84 => '„',    // Double low-9 quotation mark
            0x85 => '…',    // Horizontal ellipsis
            0x86 => '†',    // Dagger
            0x87 => '‡',    // Double dagger
            0x88 => 'ˆ',    // Modifier letter circumflex accent
            0x89 => '‰',    // Per mille sign
            0x8A => 'Š',    // Latin capital letter S with caron
            0x8B => '‹',    // Single left-pointing angle quotation mark
            0x8C => 'Œ',    // Latin capital ligature OE
            0x8E => 'Ž',    // Latin capital letter Z with caron
            0x91 => '‘',    // Left single quotation mark
            0x92 => '’',    // Right single quotation mark
            0x93 => '“',    // Left double quotation mark
            0x94 => '”',    // Right double quotation mark
            0x95 => '•',    // Bullet
            0x96 => '–',    // En dash (U+2013)
            0x97 => '—',    // Em dash (U+2014)
            0x98 => '˜',    // Small tilde
            0x99 => '™',    // Trade mark sign
            0x9A => 'š',    // Latin small letter s with caron
            0x9B => '›',    // Single right-pointing angle quotation mark
            0x9C => 'œ',    // Latin small ligature oe
            0x9E => 'ž',    // Latin small letter z with caron
            0x9F => 'Ÿ',    // Latin capital letter Y with diaeresis
            _ => b as char, // ASCII (0x00..=0x7F) and Latin-1 supplement (0xA0..=0xFF)
        }
    }

    /// Applies a named base encoding (e.g., `/MacRomanEncoding` or `/WinAnsiEncoding`) per ISO 32000-2 §9.6.5
    pub fn apply_base_encoding(&mut self, encoding_name: &str) {
        if encoding_name == "MacRomanEncoding" {
            for &(code, s) in MAC_ROMAN_HIGH_BYTES {
                self.encoding_map.insert(code as u32, s.to_string());
            }
        }
    }

    /// Applies an entry from a font `/Encoding` `/Differences` array per ISO 32000-2 §9.6.5.2
    pub fn apply_differences_entry(&mut self, code: u32, glyph_name: &str) {
        if let Some(mapped) = Self::resolve_glyph_name(glyph_name) {
            self.encoding_map.insert(code, mapped);
        }
    }

    /// Resolves an Adobe Glyph List (AGL) or `uniXXXX`/`uXXXX` glyph name to its Unicode string
    pub fn resolve_glyph_name(raw_name: &str) -> Option<String> {
        let base = raw_name.split('.').next().unwrap_or(raw_name);
        if base.is_empty() || base == ".notdef" {
            return None;
        }

        // Single ASCII letter or digit
        if base.len() == 1 {
            let b = base.as_bytes()[0];
            if b.is_ascii_alphanumeric() {
                return Some(base.to_string());
            }
        }

        // uniXXXX (one or more 4-hex-digit UTF-16 code units)
        if let Some(hex_part) = base.strip_prefix("uni") {
            if !hex_part.is_empty()
                && hex_part.len() % 4 == 0
                && hex_part.bytes().all(|b| b.is_ascii_hexdigit())
            {
                let mut u16s = Vec::with_capacity(hex_part.len() / 4);
                for chunk in hex_part.as_bytes().chunks_exact(4) {
                    if let Ok(s) = std::str::from_utf8(chunk) {
                        if let Ok(v) = u16::from_str_radix(s, 16) {
                            u16s.push(v);
                        }
                    }
                }
                if let Ok(decoded) = String::from_utf16(&u16s) {
                    if !decoded.is_empty() {
                        return Some(decoded);
                    }
                }
            }
        }

        // uXXXX .. uXXXXXX scalar value
        if let Some(hex_part) = base.strip_prefix('u') {
            if (4..=6).contains(&hex_part.len()) && hex_part.bytes().all(|b| b.is_ascii_hexdigit())
            {
                if let Ok(code) = u32::from_str_radix(hex_part, 16) {
                    if let Some(ch) = char::from_u32(code) {
                        return Some(ch.to_string());
                    }
                }
            }
        }

        let mapped = match base {
            // Ligatures
            "fi" => "fi",
            "fl" => "fl",
            "ff" => "ff",
            "ffi" => "ffi",
            "ffl" => "ffl",
            "AE" => "Æ",
            "ae" => "æ",
            "OE" => "Œ",
            "oe" => "œ",
            "IJ" => "IJ",
            "ij" => "ij",
            // Whitespace & ASCII punctuation / digits
            "space" => " ",
            "nbspace" | "nonbreakingspace" => "\u{00A0}",
            "exclam" => "!",
            "quotedbl" => "\"",
            "numbersign" => "#",
            "dollar" => "$",
            "percent" => "%",
            "ampersand" => "&",
            "quotesingle" => "'",
            "parenleft" => "(",
            "parenright" => ")",
            "asterisk" => "*",
            "plus" => "+",
            "comma" => ",",
            "hyphen" | "minus" => "-",
            "sfthyphen" | "softhyphen" => "\u{00AD}",
            "period" => ".",
            "slash" => "/",
            "zero" => "0",
            "one" => "1",
            "two" => "2",
            "three" => "3",
            "four" => "4",
            "five" => "5",
            "six" => "6",
            "seven" => "7",
            "eight" => "8",
            "nine" => "9",
            "colon" => ":",
            "semicolon" => ";",
            "less" => "<",
            "equal" => "=",
            "greater" => ">",
            "question" => "?",
            "at" => "@",
            "bracketleft" => "[",
            "backslash" => "\\",
            "bracketright" => "]",
            "asciicircum" => "^",
            "underscore" => "_",
            "grave" => "`",
            "braceleft" => "{",
            "bar" | "brokenbar" => "|",
            "braceright" => "}",
            "asciitilde" => "~",
            // Typography & Symbols
            "bullet" => "•",
            "endash" => "–",
            "emdash" => "—",
            "quoteleft" => "‘",
            "quoteright" => "’",
            "quotedblleft" => "“",
            "quotedblright" => "”",
            "quotesinglbase" => "‚",
            "quotedblbase" => "„",
            "guillemotleft" => "«",
            "guillemotright" => "»",
            "guilsinglleft" => "‹",
            "guilsinglright" => "›",
            "ellipsis" => "…",
            "dagger" => "†",
            "daggerdbl" => "‡",
            "perthousand" => "‰",
            "Euro" | "euro" => "€",
            "sterling" => "£",
            "yen" => "¥",
            "cent" => "¢",
            "currency" => "¤",
            "florin" => "ƒ",
            "copyright" => "©",
            "registered" => "®",
            "trademark" => "™",
            "degree" => "°",
            "plusminus" => "±",
            "multiply" => "×",
            "divide" => "÷",
            "section" => "§",
            "paragraph" => "¶",
            "ordfeminine" => "ª",
            "ordmasculine" => "º",
            "exclamdown" => "¡",
            "questiondown" => "¿",
            "logicalnot" => "¬",
            "mu" | "micro" => "µ",
            "periodcentered" | "middot" => "·",
            "onesuperior" => "¹",
            "twosuperior" => "²",
            "threesuperior" => "³",
            "onequarter" => "¼",
            "onehalf" => "½",
            "threequarters" => "¾",
            // Latin-1 & Latin Extended Accents
            "Agrave" => "À",
            "Aacute" => "Á",
            "Acircumflex" => "Â",
            "Atilde" => "Ã",
            "Adieresis" => "Ä",
            "Aring" => "Å",
            "Ccedilla" => "Ç",
            "Egrave" => "È",
            "Eacute" => "É",
            "Ecircumflex" => "Ê",
            "Edieresis" => "Ë",
            "Igrave" => "Ì",
            "Iacute" => "Í",
            "Icircumflex" => "Î",
            "Idieresis" => "Ï",
            "Eth" => "Ð",
            "Ntilde" => "Ñ",
            "Ograve" => "Ò",
            "Oacute" => "Ó",
            "Ocircumflex" => "Ô",
            "Otilde" => "Õ",
            "Odieresis" => "Ö",
            "Oslash" => "Ø",
            "Ugrave" => "Ù",
            "Uacute" => "Ú",
            "Ucircumflex" => "Û",
            "Udieresis" => "Ü",
            "Yacute" => "Ý",
            "Ydieresis" => "Ÿ",
            "Thorn" => "Þ",
            "germandbls" => "ß",
            "agrave" => "à",
            "aacute" => "á",
            "acircumflex" => "â",
            "atilde" => "ã",
            "adieresis" => "ä",
            "aring" => "å",
            "ccedilla" => "ç",
            "egrave" => "è",
            "eacute" => "é",
            "ecircumflex" => "ê",
            "edieresis" => "ë",
            "igrave" => "ì",
            "iacute" => "í",
            "icircumflex" => "î",
            "idieresis" => "ï",
            "eth" => "ð",
            "ntilde" => "ñ",
            "ograve" => "ò",
            "oacute" => "ó",
            "ocircumflex" => "ô",
            "otilde" => "õ",
            "odieresis" => "ö",
            "oslash" => "ø",
            "ugrave" => "ù",
            "uacute" => "ú",
            "ucircumflex" => "û",
            "udieresis" => "ü",
            "yacute" => "ý",
            "thorn" => "þ",
            "ydieresis" => "ÿ",
            "Scaron" => "Š",
            "scaron" => "š",
            "Zcaron" => "Ž",
            "zcaron" => "ž",
            "Lslash" => "Ł",
            "lslash" => "ł",
            "dotlessi" => "ı",
            "circumflex" => "ˆ",
            "tilde" => "˜",
            "macron" => "¯",
            "acute" => "´",
            "dieresis" => "¨",
            "cedilla" => "¸",
            _ => return None,
        };
        Some(mapped.to_string())
    }

    /// Converts a raw character code to Unicode string via /ToUnicode CMap, /Encoding (/Differences or BaseEncoding), or fallback to Windows-1252 / Latin-1 / ASCII per ISO 32000-2:2020 §9.10.2
    pub fn decode_char(&self, char_code: u32) -> String {
        if let Some(s) = self.to_unicode.get(&char_code) {
            return s.clone();
        }
        if let Some(s) = self.encoding_map.get(&char_code) {
            return s.clone();
        }
        // Symbol / ZapfDingbats use font-specific built-in encodings
        // (ISO 32000-1 Annex D), not WinAnsi: e.g. Symbol code 0x61 is
        // alpha, ZapfDingbats code 0x33 is a check mark.
        if char_code < 256 {
            let lower = self.base_font.to_lowercase();
            let builtin = if lower.contains("symbol") {
                Some(SYMBOL_ENCODING[char_code as usize])
            } else if lower.contains("zapf") || lower.contains("dingbat") {
                Some(ZAPF_DINGBATS_ENCODING[char_code as usize])
            } else {
                None
            };
            if let Some(c) = builtin {
                if c != '\0' {
                    return c.to_string();
                }
            }
        }
        if char_code < 256 {
            let c = Self::cp1252_to_char(char_code as u8);
            return c.to_string();
        }
        char::from_u32(char_code)
            .map(|c| c.to_string())
            .unwrap_or_default()
    }

    /// Decodes a PDF text string byte sequence into Unicode characters with per-glyph advances
    pub fn decode_string(&self, bytes: &[u8]) -> Vec<(String, f32)> {
        let mut result = Vec::new();
        let mut i = 0;

        // Check if 2-byte CID font
        let is_cid = self.subtype == "Type0";

        while i < bytes.len() {
            let char_code = if is_cid && i + 1 < bytes.len() {
                let code = ((bytes[i] as u32) << 8) | (bytes[i + 1] as u32);
                i += 2;
                code
            } else {
                let code = bytes[i] as u32;
                i += 1;
                code
            };

            let ch = self.decode_char(char_code);
            let width = self.get_char_width(char_code) / 1000.0;
            result.push((ch, width));
        }

        result
    }

    /// Parses a /ToUnicode CMap stream
    pub fn parse_to_unicode(&mut self, cmap_bytes: &[u8]) {
        let mut lexer = Lexer::new(cmap_bytes);
        while let Ok(Some(tok)) = lexer.next_token() {
            if let Token::Keyword(ref kw) = tok {
                if kw == "beginbfchar" {
                    self.parse_bfchar(&mut lexer);
                } else if kw == "beginbfrange" {
                    self.parse_bfrange(&mut lexer);
                }
            }
        }
    }

    fn parse_bfchar(&mut self, lexer: &mut Lexer) {
        while let Ok(Some(src_tok)) = lexer.next_token() {
            match src_tok {
                Token::HexString(src_bytes) => {
                    if let Ok(Some(dst_tok)) = lexer.next_token() {
                        let dst_str = match dst_tok {
                            Token::HexString(dst_bytes) => decode_utf16_be(&dst_bytes),
                            Token::LiteralString(dst_bytes) => decode_pdf_text_string(&dst_bytes),
                            _ => continue,
                        };
                        let src_code = read_code(&src_bytes);
                        self.to_unicode.insert(src_code, dst_str);
                    }
                }
                Token::Keyword(ref k) if k == "endbfchar" => break,
                _ => break,
            }
        }
    }

    fn parse_bfrange(&mut self, lexer: &mut Lexer) {
        while let Ok(Some(start_tok)) = lexer.next_token() {
            match start_tok {
                Token::HexString(start_bytes) => {
                    let end_bytes = match lexer.next_token() {
                        Ok(Some(Token::HexString(b))) => b,
                        _ => break,
                    };
                    let dst_tok = match lexer.next_token() {
                        Ok(Some(t)) => t,
                        _ => break,
                    };

                    let start_code = read_code(&start_bytes);
                    let end_code = read_code(&end_bytes);

                    match dst_tok {
                        Token::HexString(dst_bytes) => {
                            let base_dst = read_code(&dst_bytes);
                            for (c, current_dst) in (start_code..=end_code).zip(base_dst..) {
                                let ch_str = char::from_u32(current_dst)
                                    .map(|ch| ch.to_string())
                                    .unwrap_or_default();
                                self.to_unicode.insert(c, ch_str);
                            }
                        }
                        Token::ArrayOpen => {
                            // Array of mappings
                            let mut cur = start_code;
                            while let Ok(Some(t)) = lexer.next_token() {
                                if t == Token::ArrayClose {
                                    break;
                                }
                                match t {
                                    Token::HexString(db) => {
                                        let s = decode_utf16_be(&db);
                                        self.to_unicode.insert(cur, s);
                                        cur += 1;
                                    }
                                    Token::LiteralString(db) => {
                                        let s = decode_pdf_text_string(&db);
                                        self.to_unicode.insert(cur, s);
                                        cur += 1;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        _ => break,
                    }
                }
                Token::Keyword(ref k) if k == "endbfrange" => break,
                _ => break,
            }
        }
    }
}

fn read_code(bytes: &[u8]) -> u32 {
    let mut code = 0u32;
    for &b in bytes {
        code = (code << 8) | (b as u32);
    }
    code
}

/// Decodes a PDF 2.0 (ISO 32000-2:2020 §7.9.2.2) text string:
/// - `0xEF 0xBB 0xBF` prefix -> UTF-8 encoded string (new in PDF 2.0)
/// - `0xFE 0xFF` prefix -> UTF-16BE encoded string
/// - Otherwise valid UTF-8 or PDFDocEncoding / Windows-1252 fallback
pub fn decode_pdf_text_string(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(rest).into_owned();
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        return decode_utf16_be(rest);
    }
    if let Ok(utf8_str) = std::str::from_utf8(bytes) {
        return utf8_str.to_string();
    }
    bytes.iter().map(|&b| PdfFont::cp1252_to_char(b)).collect()
}

fn decode_utf16_be(bytes: &[u8]) -> String {
    // ISO 32000-2:2020 §7.9.2.2: Support UTF-8 BOM (EF BB BF) and UTF-16BE BOM (FE FF)
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(rest).into_owned();
    }
    let payload = bytes.strip_prefix(&[0xFE, 0xFF]).unwrap_or(bytes);
    if payload.len() % 2 == 0 {
        let u16s: Vec<u16> = payload
            .chunks_exact(2)
            .map(|chunk| ((chunk[0] as u16) << 8) | (chunk[1] as u16))
            .collect();
        if let Ok(s) = String::from_utf16(&u16s) {
            return s;
        }
    }
    String::from_utf8_lossy(payload).to_string()
}

static MAC_ROMAN_HIGH_BYTES: &[(u8, &str)] = &[
    (0x80, "Ä"),
    (0x81, "Å"),
    (0x82, "Ç"),
    (0x83, "É"),
    (0x84, "Ñ"),
    (0x85, "Ö"),
    (0x86, "Ü"),
    (0x87, "á"),
    (0x88, "à"),
    (0x89, "â"),
    (0x8A, "ä"),
    (0x8B, "ã"),
    (0x8C, "å"),
    (0x8D, "ç"),
    (0x8E, "é"),
    (0x8F, "è"),
    (0x90, "ê"),
    (0x91, "ë"),
    (0x92, "í"),
    (0x93, "ì"),
    (0x94, "î"),
    (0x95, "ï"),
    (0x96, "ñ"),
    (0x97, "ó"),
    (0x98, "ò"),
    (0x99, "ô"),
    (0x9A, "ö"),
    (0x9B, "õ"),
    (0x9C, "ú"),
    (0x9D, "ù"),
    (0x9E, "û"),
    (0x9F, "ü"),
    (0xA0, "†"),
    (0xA1, "°"),
    (0xA2, "¢"),
    (0xA3, "£"),
    (0xA4, "§"),
    (0xA5, "•"),
    (0xA6, "¶"),
    (0xA7, "ß"),
    (0xA8, "®"),
    (0xA9, "©"),
    (0xAA, "™"),
    (0xAB, "´"),
    (0xAC, "¨"),
    (0xAE, "Æ"),
    (0xAF, "Ø"),
    (0xB4, "¥"),
    (0xB5, "µ"),
    (0xBB, "ª"),
    (0xBC, "º"),
    (0xBE, "æ"),
    (0xBF, "ø"),
    (0xC0, "¿"),
    (0xC1, "¡"),
    (0xC2, "¬"),
    (0xC4, "ƒ"),
    (0xC7, "«"),
    (0xC8, "»"),
    (0xC9, "…"),
    (0xCA, "\u{00A0}"),
    (0xCB, "À"),
    (0xCC, "Ã"),
    (0xCD, "Õ"),
    (0xCE, "Œ"),
    (0xCF, "œ"),
    (0xD0, "–"),
    (0xD1, "—"),
    (0xD2, "“"),
    (0xD3, "”"),
    (0xD4, "‘"),
    (0xD5, "’"),
    (0xD6, "÷"),
    (0xD8, "ÿ"),
    (0xD9, "Ÿ"),
    (0xDA, "/"),
    (0xDB, "€"),
    (0xDC, "‹"),
    (0xDD, "›"),
    (0xDE, "fi"),
    (0xDF, "fl"),
    (0xE0, "‡"),
    (0xE1, "·"),
    (0xE2, "‚"),
    (0xE3, "„"),
    (0xE4, "‰"),
    (0xE5, "Â"),
    (0xE6, "Ê"),
    (0xE7, "Á"),
    (0xE8, "Ë"),
    (0xE9, "È"),
    (0xEA, "Í"),
    (0xEB, "Î"),
    (0xEC, "Ï"),
    (0xED, "Ì"),
    (0xEE, "Ó"),
    (0xEF, "Ô"),
    (0xF1, "Ò"),
    (0xF2, "Ú"),
    (0xF3, "Û"),
    (0xF4, "Ù"),
    (0xF5, "ı"),
    (0xF6, "ˆ"),
    (0xF7, "˜"),
    (0xF8, "¯"),
    (0xFA, "˙"),
    (0xFB, "˚"),
    (0xFC, "¸"),
    (0xFD, "˝"),
    (0xFE, "˛"),
    (0xFF, "ˇ"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_font_to_unicode_cmap() {
        let cmap = b"/CIDInit /ProcSet findresource begin\n\
12 dict begin\n\
begincmap\n\
1 beginbfchar\n\
<0021> <00480065006C006C006F>\n\
endbfchar\n\
1 beginbfrange\n\
<0030> <0039> <0030>\n\
endbfrange\n\
endcmap\n";

        let mut font = PdfFont::new("TestFont".into());
        font.parse_to_unicode(cmap);

        assert_eq!(font.decode_char(0x21), "Hello");
        assert_eq!(font.decode_char(0x30), "0");
        assert_eq!(font.decode_char(0x35), "5");
        assert_eq!(font.decode_char(0x39), "9");
    }

    #[test]
    fn test_pdf20_utf8_and_utf16be_bom_text_strings() {
        // ISO 32000-2:2020 §7.9.2.2 UTF-8 BOM (EF BB BF) + "São Paulo"
        let mut utf8_bom = vec![0xEF, 0xBB, 0xBF];
        utf8_bom.extend_from_slice("São Paulo".as_bytes());
        assert_eq!(decode_pdf_text_string(&utf8_bom), "São Paulo");

        // ISO 32000-2:2020 §7.9.2.2 UTF-16BE BOM (FE FF) + "Ação"
        let utf16_bom = vec![0xFE, 0xFF, 0x00, 0x41, 0x00, 0xE7, 0x00, 0xE3, 0x00, 0x6F];
        assert_eq!(decode_pdf_text_string(&utf16_bom), "Ação");
        assert_eq!(decode_utf16_be(&utf16_bom), "Ação");
    }

    #[test]
    fn test_font_encoding_differences_and_mac_roman() {
        let mut font = PdfFont::new("F1".into());
        font.apply_base_encoding("MacRomanEncoding");
        assert_eq!(font.decode_char(0x8E), "é");
        assert_eq!(font.decode_char(0xDE), "fi");

        // /Differences overrides BaseEncoding
        font.apply_differences_entry(1, "fi");
        font.apply_differences_entry(2, "eacute.sc");
        font.apply_differences_entry(3, "uni00E3");
        font.apply_differences_entry(4, "Euro");
        assert_eq!(font.decode_char(1), "fi");
        assert_eq!(font.decode_char(2), "é");
        assert_eq!(font.decode_char(3), "ã");
        assert_eq!(font.decode_char(4), "€");
    }

    #[test]
    fn test_symbol_afm_widths_and_builtin_encoding() {
        let mut font = PdfFont::new("F1".into());
        font.set_base_font("Symbol");
        // AFM advance widths (1000 units/em), no explicit /Widths
        assert_eq!(font.get_char_width(0x20), 250.0); // space
        assert_eq!(font.get_char_width(0x61), 631.0); // alpha
        assert_eq!(font.get_char_width(0x62), 549.0); // beta
        assert_eq!(font.get_char_width(0xF2), 274.0); // integral
                                                      // Built-in Symbol encoding, not WinAnsi
        assert_eq!(font.decode_char(0x61), "α");
        assert_eq!(font.decode_char(0x62), "β");
        assert_eq!(font.decode_char(0x70), "π");
        assert_eq!(font.decode_char(0x22), "∀"); // universal
        assert_eq!(font.decode_char(0xF2), "∫"); // integral
        assert_eq!(font.decode_char(0xA5), "∞"); // infinity
                                                 // /ToUnicode still wins over the built-in encoding
        font.to_unicode.insert(0x61, "A".to_string());
        assert_eq!(font.decode_char(0x61), "A");
    }

    #[test]
    fn test_zapf_dingbats_afm_widths_and_builtin_encoding() {
        let mut font = PdfFont::new("F1".into());
        font.set_base_font("ZapfDingbats");
        assert_eq!(font.get_char_width(0x20), 278.0); // space
        assert_eq!(font.get_char_width(0x21), 974.0); // a1 scissors
        assert_eq!(font.get_char_width(0x33), 755.0); // a19 check mark
                                                      // Built-in ZapfDingbats encoding (ITC glyph list), not WinAnsi
        assert_eq!(font.decode_char(0x21), "✁"); // a1
        assert_eq!(font.decode_char(0x33), "✓"); // a19
        assert_eq!(font.decode_char(0x34), "✔"); // a20
        assert_eq!(font.decode_char(0x6C), "●"); // a71
    }
}

pub static TIMES_ROMAN_WIDTHS: [f32; 256] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 260.0, 0.0, 0.0, 0.0, 260.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 250.0, 333.0, 408.0,
    500.0, 500.0, 833.0, 778.0, 180.0, 333.0, 333.0, 500.0, 564.0, 250.0, 333.0, 250.0, 278.0,
    500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 278.0, 278.0, 564.0,
    564.0, 564.0, 444.0, 921.0, 722.0, 667.0, 667.0, 722.0, 611.0, 556.0, 722.0, 722.0, 333.0,
    389.0, 722.0, 611.0, 889.0, 722.0, 722.0, 556.0, 722.0, 667.0, 556.0, 611.0, 722.0, 722.0,
    944.0, 722.0, 722.0, 611.0, 333.0, 278.0, 333.0, 469.0, 500.0, 333.0, 444.0, 500.0, 444.0,
    500.0, 444.0, 333.0, 500.0, 500.0, 278.0, 278.0, 500.0, 278.0, 778.0, 500.0, 500.0, 500.0,
    500.0, 333.0, 389.0, 278.0, 500.0, 500.0, 722.0, 500.0, 500.0, 444.0, 480.0, 200.0, 480.0,
    541.0, 0.0, 500.0, 500.0, 333.0, 500.0, 444.0, 1000.0, 500.0, 500.0, 333.0, 1000.0, 556.0,
    333.0, 889.0, 500.0, 611.0, 500.0, 500.0, 333.0, 333.0, 444.0, 444.0, 350.0, 500.0, 1000.0,
    333.0, 980.0, 389.0, 333.0, 722.0, 500.0, 444.0, 722.0, 250.0, 333.0, 500.0, 500.0, 500.0,
    500.0, 200.0, 500.0, 333.0, 760.0, 276.0, 500.0, 564.0, 333.0, 760.0, 333.0, 400.0, 564.0,
    300.0, 300.0, 333.0, 500.0, 453.0, 250.0, 333.0, 300.0, 310.0, 500.0, 750.0, 750.0, 750.0,
    444.0, 722.0, 722.0, 722.0, 722.0, 722.0, 722.0, 889.0, 667.0, 611.0, 611.0, 611.0, 611.0,
    333.0, 333.0, 333.0, 333.0, 722.0, 722.0, 722.0, 722.0, 722.0, 722.0, 722.0, 564.0, 722.0,
    722.0, 722.0, 722.0, 722.0, 722.0, 556.0, 500.0, 444.0, 444.0, 444.0, 444.0, 444.0, 444.0,
    667.0, 444.0, 444.0, 444.0, 444.0, 444.0, 278.0, 278.0, 278.0, 278.0, 500.0, 500.0, 500.0,
    500.0, 500.0, 500.0, 500.0, 564.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0,
];

pub static TIMES_BOLD_WIDTHS: [f32; 256] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 260.0, 0.0, 0.0, 0.0, 260.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 250.0, 333.0, 555.0,
    500.0, 500.0, 1000.0, 833.0, 278.0, 333.0, 333.0, 500.0, 570.0, 250.0, 333.0, 250.0, 278.0,
    500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 333.0, 333.0, 570.0,
    570.0, 570.0, 500.0, 930.0, 722.0, 667.0, 722.0, 722.0, 667.0, 611.0, 778.0, 778.0, 389.0,
    500.0, 778.0, 667.0, 944.0, 722.0, 778.0, 611.0, 778.0, 722.0, 556.0, 667.0, 722.0, 722.0,
    1000.0, 722.0, 722.0, 667.0, 333.0, 278.0, 333.0, 581.0, 500.0, 333.0, 500.0, 556.0, 444.0,
    556.0, 444.0, 333.0, 500.0, 556.0, 278.0, 333.0, 556.0, 278.0, 833.0, 556.0, 500.0, 556.0,
    556.0, 444.0, 389.0, 333.0, 556.0, 500.0, 722.0, 500.0, 500.0, 444.0, 394.0, 220.0, 394.0,
    520.0, 0.0, 500.0, 500.0, 333.0, 500.0, 500.0, 1000.0, 500.0, 500.0, 333.0, 1000.0, 556.0,
    333.0, 1000.0, 500.0, 667.0, 500.0, 500.0, 333.0, 333.0, 500.0, 500.0, 350.0, 500.0, 1000.0,
    333.0, 1000.0, 389.0, 333.0, 722.0, 500.0, 444.0, 722.0, 250.0, 333.0, 500.0, 500.0, 500.0,
    500.0, 220.0, 500.0, 333.0, 747.0, 300.0, 500.0, 570.0, 333.0, 747.0, 333.0, 400.0, 570.0,
    300.0, 300.0, 333.0, 556.0, 540.0, 250.0, 333.0, 300.0, 330.0, 500.0, 750.0, 750.0, 750.0,
    500.0, 722.0, 722.0, 722.0, 722.0, 722.0, 722.0, 1000.0, 722.0, 667.0, 667.0, 667.0, 667.0,
    389.0, 389.0, 389.0, 389.0, 722.0, 722.0, 778.0, 778.0, 778.0, 778.0, 778.0, 570.0, 778.0,
    722.0, 722.0, 722.0, 722.0, 722.0, 611.0, 556.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0,
    722.0, 444.0, 444.0, 444.0, 444.0, 444.0, 278.0, 278.0, 278.0, 278.0, 500.0, 556.0, 500.0,
    500.0, 500.0, 500.0, 500.0, 570.0, 500.0, 556.0, 556.0, 556.0, 556.0, 500.0, 556.0, 500.0,
];

pub static HELVETICA_WIDTHS: [f32; 256] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 260.0, 0.0, 0.0, 0.0, 260.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 278.0, 278.0, 355.0,
    556.0, 556.0, 889.0, 667.0, 191.0, 333.0, 333.0, 389.0, 584.0, 278.0, 333.0, 278.0, 278.0,
    556.0, 556.0, 556.0, 556.0, 556.0, 556.0, 556.0, 556.0, 556.0, 556.0, 278.0, 278.0, 584.0,
    584.0, 584.0, 556.0, 1015.0, 667.0, 667.0, 722.0, 722.0, 667.0, 611.0, 778.0, 722.0, 278.0,
    500.0, 667.0, 556.0, 833.0, 722.0, 778.0, 667.0, 778.0, 722.0, 667.0, 611.0, 722.0, 667.0,
    944.0, 667.0, 667.0, 611.0, 278.0, 278.0, 278.0, 469.0, 556.0, 333.0, 556.0, 556.0, 500.0,
    556.0, 556.0, 278.0, 556.0, 556.0, 222.0, 222.0, 500.0, 222.0, 833.0, 556.0, 556.0, 556.0,
    556.0, 333.0, 500.0, 278.0, 556.0, 500.0, 722.0, 500.0, 500.0, 500.0, 334.0, 260.0, 334.0,
    584.0, 0.0, 556.0, 500.0, 222.0, 556.0, 333.0, 1000.0, 556.0, 556.0, 333.0, 1000.0, 667.0,
    333.0, 1000.0, 500.0, 611.0, 500.0, 500.0, 222.0, 222.0, 333.0, 333.0, 350.0, 556.0, 1000.0,
    333.0, 1000.0, 500.0, 333.0, 944.0, 500.0, 500.0, 667.0, 278.0, 333.0, 556.0, 556.0, 556.0,
    556.0, 260.0, 556.0, 333.0, 737.0, 370.0, 556.0, 584.0, 333.0, 737.0, 333.0, 400.0, 584.0,
    333.0, 333.0, 333.0, 556.0, 537.0, 278.0, 333.0, 333.0, 365.0, 556.0, 834.0, 834.0, 834.0,
    611.0, 667.0, 667.0, 667.0, 667.0, 667.0, 667.0, 1000.0, 722.0, 667.0, 667.0, 667.0, 667.0,
    278.0, 278.0, 278.0, 278.0, 722.0, 722.0, 778.0, 778.0, 778.0, 778.0, 778.0, 584.0, 778.0,
    722.0, 722.0, 722.0, 722.0, 667.0, 667.0, 611.0, 556.0, 556.0, 556.0, 556.0, 556.0, 556.0,
    889.0, 500.0, 556.0, 556.0, 556.0, 556.0, 278.0, 278.0, 278.0, 278.0, 556.0, 556.0, 556.0,
    556.0, 556.0, 556.0, 556.0, 584.0, 611.0, 556.0, 556.0, 556.0, 556.0, 500.0, 556.0, 500.0,
];

pub static HELVETICA_BOLD_WIDTHS: [f32; 256] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 260.0, 0.0, 0.0, 0.0, 260.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 278.0, 333.0, 474.0,
    556.0, 556.0, 889.0, 722.0, 238.0, 333.0, 333.0, 389.0, 584.0, 278.0, 333.0, 278.0, 278.0,
    556.0, 556.0, 556.0, 556.0, 556.0, 556.0, 556.0, 556.0, 556.0, 556.0, 333.0, 333.0, 584.0,
    584.0, 584.0, 611.0, 975.0, 722.0, 722.0, 722.0, 722.0, 667.0, 611.0, 778.0, 722.0, 278.0,
    556.0, 722.0, 611.0, 833.0, 722.0, 778.0, 667.0, 778.0, 722.0, 667.0, 611.0, 722.0, 667.0,
    944.0, 667.0, 667.0, 611.0, 333.0, 278.0, 333.0, 584.0, 556.0, 333.0, 556.0, 611.0, 556.0,
    611.0, 556.0, 333.0, 611.0, 611.0, 278.0, 278.0, 556.0, 278.0, 889.0, 611.0, 611.0, 611.0,
    611.0, 389.0, 556.0, 333.0, 611.0, 556.0, 778.0, 556.0, 556.0, 500.0, 389.0, 280.0, 389.0,
    584.0, 0.0, 556.0, 500.0, 278.0, 556.0, 500.0, 1000.0, 556.0, 556.0, 333.0, 1000.0, 667.0,
    333.0, 1000.0, 500.0, 611.0, 500.0, 500.0, 278.0, 278.0, 500.0, 500.0, 350.0, 556.0, 1000.0,
    333.0, 1000.0, 556.0, 333.0, 944.0, 500.0, 500.0, 667.0, 278.0, 333.0, 556.0, 556.0, 556.0,
    556.0, 280.0, 556.0, 333.0, 737.0, 370.0, 556.0, 584.0, 333.0, 737.0, 333.0, 400.0, 584.0,
    333.0, 333.0, 333.0, 611.0, 556.0, 278.0, 333.0, 333.0, 365.0, 556.0, 834.0, 834.0, 834.0,
    611.0, 722.0, 722.0, 722.0, 722.0, 722.0, 722.0, 1000.0, 722.0, 667.0, 667.0, 667.0, 667.0,
    278.0, 278.0, 278.0, 278.0, 722.0, 722.0, 778.0, 778.0, 778.0, 778.0, 778.0, 584.0, 778.0,
    722.0, 722.0, 722.0, 722.0, 667.0, 667.0, 611.0, 556.0, 556.0, 556.0, 556.0, 556.0, 556.0,
    889.0, 556.0, 556.0, 556.0, 556.0, 556.0, 278.0, 278.0, 278.0, 278.0, 611.0, 611.0, 611.0,
    611.0, 611.0, 611.0, 611.0, 584.0, 611.0, 611.0, 611.0, 611.0, 611.0, 556.0, 611.0, 556.0,
];

pub static COURIER_WIDTHS: [f32; 256] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 260.0, 0.0, 0.0, 0.0, 260.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 0.0, 600.0, 500.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 500.0, 600.0, 500.0, 500.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 500.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
];

pub static COURIER_BOLD_WIDTHS: [f32; 256] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 260.0, 0.0, 0.0, 0.0, 260.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 0.0, 600.0, 500.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 500.0, 600.0, 500.0, 500.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 500.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
];

/// Adobe Core 14 AFM advance widths (1000 units/em) and built-in
/// font-specific encodings for Symbol and ZapfDingbats, completing the
/// standard 14 fonts alongside Helvetica/Times/Courier above.
/// Widths from the Adobe AFM files; Symbol encoding per the Adobe
/// Symbol Encoding to Unicode table (extender pieces keep their
/// Corporate Use assignments, e.g. radicalex = U+F8E5) and
/// ZapfDingbats per the ITC Zapf Dingbats Glyph List (a1 = U+2701, ...).
/// `'\0'` marks codes with no glyph in the built-in encoding.
pub static SYMBOL_WIDTHS: [f32; 256] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 250.0, 333.0, 713.0, 500.0,
    549.0, 833.0, 778.0, 439.0, 333.0, 333.0, 500.0, 549.0, 250.0, 549.0, 250.0, 278.0, 500.0,
    500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 278.0, 278.0, 549.0, 549.0,
    549.0, 444.0, 549.0, 722.0, 667.0, 722.0, 612.0, 611.0, 763.0, 603.0, 722.0, 333.0, 631.0,
    722.0, 686.0, 889.0, 722.0, 722.0, 768.0, 741.0, 556.0, 592.0, 611.0, 690.0, 439.0, 768.0,
    645.0, 795.0, 611.0, 333.0, 863.0, 333.0, 658.0, 500.0, 500.0, 631.0, 549.0, 549.0, 494.0,
    439.0, 521.0, 411.0, 603.0, 329.0, 603.0, 549.0, 549.0, 576.0, 521.0, 549.0, 549.0, 521.0,
    549.0, 603.0, 439.0, 576.0, 713.0, 686.0, 493.0, 686.0, 494.0, 480.0, 200.0, 480.0, 549.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 750.0, 620.0, 247.0, 549.0,
    167.0, 713.0, 500.0, 753.0, 753.0, 753.0, 753.0, 1042.0, 987.0, 603.0, 987.0, 603.0, 400.0,
    549.0, 411.0, 549.0, 549.0, 713.0, 494.0, 460.0, 549.0, 549.0, 549.0, 549.0, 1000.0, 603.0,
    1000.0, 658.0, 823.0, 686.0, 795.0, 987.0, 768.0, 768.0, 823.0, 768.0, 768.0, 713.0, 713.0,
    713.0, 713.0, 713.0, 713.0, 713.0, 768.0, 713.0, 790.0, 790.0, 890.0, 823.0, 549.0, 250.0,
    713.0, 603.0, 603.0, 1042.0, 987.0, 603.0, 987.0, 603.0, 494.0, 329.0, 790.0, 790.0, 786.0,
    713.0, 384.0, 384.0, 384.0, 384.0, 384.0, 384.0, 494.0, 494.0, 494.0, 494.0, 0.0, 329.0, 274.0,
    686.0, 686.0, 686.0, 384.0, 384.0, 384.0, 384.0, 384.0, 384.0, 494.0, 494.0, 494.0, 0.0,
];

pub static SYMBOL_ENCODING: [char; 256] = [
    '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0',
    '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0',
    '\u{0020}', '\u{0021}', '\u{2200}', '\u{0023}', '\u{2203}', '\u{0025}', '\u{0026}', '\u{220B}',
    '\u{0028}', '\u{0029}', '\u{2217}', '\u{002B}', '\u{002C}', '\u{2212}', '\u{002E}', '\u{002F}',
    '\u{0030}', '\u{0031}', '\u{0032}', '\u{0033}', '\u{0034}', '\u{0035}', '\u{0036}', '\u{0037}',
    '\u{0038}', '\u{0039}', '\u{003A}', '\u{003B}', '\u{003C}', '\u{003D}', '\u{003E}', '\u{003F}',
    '\u{2245}', '\u{0391}', '\u{0392}', '\u{03A7}', '\u{2206}', '\u{0395}', '\u{03A6}', '\u{0393}',
    '\u{0397}', '\u{0399}', '\u{03D1}', '\u{039A}', '\u{039B}', '\u{039C}', '\u{039D}', '\u{039F}',
    '\u{03A0}', '\u{0398}', '\u{03A1}', '\u{03A3}', '\u{03A4}', '\u{03A5}', '\u{03C2}', '\u{2126}',
    '\u{039E}', '\u{03A8}', '\u{0396}', '\u{005B}', '\u{2234}', '\u{005D}', '\u{22A5}', '\u{005F}',
    '\u{F8E5}', '\u{03B1}', '\u{03B2}', '\u{03C7}', '\u{03B4}', '\u{03B5}', '\u{03C6}', '\u{03B3}',
    '\u{03B7}', '\u{03B9}', '\u{03D5}', '\u{03BA}', '\u{03BB}', '\u{00B5}', '\u{03BD}', '\u{03BF}',
    '\u{03C0}', '\u{03B8}', '\u{03C1}', '\u{03C3}', '\u{03C4}', '\u{03C5}', '\u{03D6}', '\u{03C9}',
    '\u{03BE}', '\u{03C8}', '\u{03B6}', '\u{007B}', '\u{007C}', '\u{007D}', '\u{223C}', '\0', '\0',
    '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0',
    '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0',
    '\u{20AC}', '\u{03D2}', '\u{2032}', '\u{2264}', '\u{2044}', '\u{221E}', '\u{0192}', '\u{2663}',
    '\u{2666}', '\u{2665}', '\u{2660}', '\u{2194}', '\u{2190}', '\u{2191}', '\u{2192}', '\u{2193}',
    '\u{00B0}', '\u{00B1}', '\u{2033}', '\u{2265}', '\u{00D7}', '\u{221D}', '\u{2202}', '\u{2022}',
    '\u{00F7}', '\u{2260}', '\u{2261}', '\u{2248}', '\u{2026}', '\u{F8E6}', '\u{F8E7}', '\u{21B5}',
    '\u{2135}', '\u{2111}', '\u{211C}', '\u{2118}', '\u{2297}', '\u{2295}', '\u{2205}', '\u{2229}',
    '\u{222A}', '\u{2283}', '\u{2287}', '\u{2284}', '\u{2282}', '\u{2286}', '\u{2208}', '\u{2209}',
    '\u{2220}', '\u{2207}', '\u{00AE}', '\u{00A9}', '\u{2122}', '\u{220F}', '\u{221A}', '\u{22C5}',
    '\u{00AC}', '\u{2227}', '\u{2228}', '\u{21D4}', '\u{21D0}', '\u{21D1}', '\u{21D2}', '\u{21D3}',
    '\u{25CA}', '\u{2329}', '\u{00AE}', '\u{00A9}', '\u{2122}', '\u{2211}', '\u{F8EB}', '\u{F8EC}',
    '\u{F8ED}', '\u{F8EE}', '\u{F8EF}', '\u{F8F0}', '\u{F8F1}', '\u{F8F2}', '\u{F8F3}', '\u{F8F4}',
    '\0', '\u{232A}', '\u{222B}', '\u{2320}', '\u{F8F5}', '\u{2321}', '\u{F8F6}', '\u{F8F7}',
    '\u{F8F8}', '\u{F8F9}', '\u{F8FA}', '\u{F8FB}', '\u{F8FC}', '\u{F8FD}', '\u{F8FE}', '\0',
];

pub static ZAPF_DINGBATS_WIDTHS: [f32; 256] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 278.0, 974.0, 961.0, 974.0,
    980.0, 719.0, 789.0, 790.0, 791.0, 690.0, 960.0, 939.0, 549.0, 855.0, 911.0, 933.0, 911.0,
    945.0, 974.0, 755.0, 846.0, 762.0, 761.0, 571.0, 677.0, 763.0, 760.0, 759.0, 754.0, 494.0,
    552.0, 537.0, 577.0, 692.0, 786.0, 788.0, 788.0, 790.0, 793.0, 794.0, 816.0, 823.0, 789.0,
    841.0, 823.0, 833.0, 816.0, 831.0, 923.0, 744.0, 723.0, 749.0, 790.0, 792.0, 695.0, 776.0,
    768.0, 792.0, 759.0, 707.0, 708.0, 682.0, 701.0, 826.0, 815.0, 789.0, 789.0, 707.0, 687.0,
    696.0, 689.0, 786.0, 787.0, 713.0, 791.0, 785.0, 791.0, 873.0, 761.0, 762.0, 762.0, 759.0,
    759.0, 892.0, 892.0, 788.0, 784.0, 438.0, 138.0, 277.0, 415.0, 392.0, 392.0, 668.0, 668.0, 0.0,
    390.0, 390.0, 317.0, 317.0, 276.0, 276.0, 509.0, 509.0, 410.0, 410.0, 234.0, 234.0, 334.0,
    334.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 732.0, 544.0, 544.0, 910.0, 667.0, 760.0, 760.0, 776.0, 595.0, 694.0, 626.0, 788.0,
    788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0,
    788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0,
    788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0, 788.0,
    894.0, 838.0, 1016.0, 458.0, 748.0, 924.0, 748.0, 918.0, 927.0, 928.0, 928.0, 834.0, 873.0,
    828.0, 924.0, 924.0, 917.0, 930.0, 931.0, 463.0, 883.0, 836.0, 836.0, 867.0, 867.0, 696.0,
    696.0, 874.0, 0.0, 874.0, 760.0, 946.0, 771.0, 865.0, 771.0, 888.0, 967.0, 888.0, 831.0, 873.0,
    927.0, 970.0, 918.0, 0.0,
];

pub static ZAPF_DINGBATS_ENCODING: [char; 256] = [
    '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0',
    '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0',
    '\u{0020}', '\u{2701}', '\u{2702}', '\u{2703}', '\u{2704}', '\u{260E}', '\u{2706}', '\u{2707}',
    '\u{2708}', '\u{2709}', '\u{261B}', '\u{261E}', '\u{270C}', '\u{270D}', '\u{270E}', '\u{270F}',
    '\u{2710}', '\u{2711}', '\u{2712}', '\u{2713}', '\u{2714}', '\u{2715}', '\u{2716}', '\u{2717}',
    '\u{2718}', '\u{2719}', '\u{271A}', '\u{271B}', '\u{271C}', '\u{271D}', '\u{271E}', '\u{271F}',
    '\u{2720}', '\u{2721}', '\u{2722}', '\u{2723}', '\u{2724}', '\u{2725}', '\u{2726}', '\u{2727}',
    '\u{2605}', '\u{2729}', '\u{272A}', '\u{272B}', '\u{272C}', '\u{272D}', '\u{272E}', '\u{272F}',
    '\u{2730}', '\u{2731}', '\u{2732}', '\u{2733}', '\u{2734}', '\u{2735}', '\u{2736}', '\u{2737}',
    '\u{2738}', '\u{2739}', '\u{273A}', '\u{273B}', '\u{273C}', '\u{273D}', '\u{273E}', '\u{273F}',
    '\u{2740}', '\u{2741}', '\u{2742}', '\u{2743}', '\u{2744}', '\u{2745}', '\u{2746}', '\u{2747}',
    '\u{2748}', '\u{2749}', '\u{274A}', '\u{274B}', '\u{25CF}', '\u{274D}', '\u{25A0}', '\u{274F}',
    '\u{2750}', '\u{2751}', '\u{2752}', '\u{25B2}', '\u{25BC}', '\u{25C6}', '\u{2756}', '\u{25D7}',
    '\u{2758}', '\u{2759}', '\u{275A}', '\u{275B}', '\u{275C}', '\u{275D}', '\u{275E}', '\0',
    '\u{2768}', '\u{2769}', '\u{276A}', '\u{276B}', '\u{276C}', '\u{276D}', '\u{276E}', '\u{276F}',
    '\u{2770}', '\u{2771}', '\u{2772}', '\u{2773}', '\u{2774}', '\u{2775}', '\0', '\0', '\0', '\0',
    '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0', '\0',
    '\u{2761}', '\u{2762}', '\u{2763}', '\u{2764}', '\u{2765}', '\u{2766}', '\u{2767}', '\u{2663}',
    '\u{2666}', '\u{2665}', '\u{2660}', '\u{2460}', '\u{2461}', '\u{2462}', '\u{2463}', '\u{2464}',
    '\u{2465}', '\u{2466}', '\u{2467}', '\u{2468}', '\u{2469}', '\u{2776}', '\u{2777}', '\u{2778}',
    '\u{2779}', '\u{277A}', '\u{277B}', '\u{277C}', '\u{277D}', '\u{277E}', '\u{277F}', '\u{2780}',
    '\u{2781}', '\u{2782}', '\u{2783}', '\u{2784}', '\u{2785}', '\u{2786}', '\u{2787}', '\u{2788}',
    '\u{2789}', '\u{278A}', '\u{278B}', '\u{278C}', '\u{278D}', '\u{278E}', '\u{278F}', '\u{2790}',
    '\u{2791}', '\u{2792}', '\u{2793}', '\u{2794}', '\u{2192}', '\u{2194}', '\u{2195}', '\u{2798}',
    '\u{2799}', '\u{279A}', '\u{279B}', '\u{279C}', '\u{279D}', '\u{279E}', '\u{279F}', '\u{27A0}',
    '\u{27A1}', '\u{27A2}', '\u{27A3}', '\u{27A4}', '\u{27A5}', '\u{27A6}', '\u{27A7}', '\u{27A8}',
    '\u{27A9}', '\u{27AA}', '\u{27AB}', '\u{27AC}', '\u{27AD}', '\u{27AE}', '\u{27AF}', '\0',
    '\u{27B1}', '\u{27B2}', '\u{27B3}', '\u{27B4}', '\u{27B5}', '\u{27B6}', '\u{27B7}', '\u{27B8}',
    '\u{27B9}', '\u{27BA}', '\u{27BB}', '\u{27BC}', '\u{27BD}', '\u{27BE}', '\0',
];
