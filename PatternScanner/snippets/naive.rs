fn hex_pair_to_u8(data: &[u8]) -> Result<u8, Box<dyn std::error::Error>> {
    return Ok(u8::from_str_radix(std::str::from_utf8(data)?, 16)?);
}

fn parse_pattern_single(pattern: &[u8]) -> Vec<u16> {
    let mut output: Vec<u16> = Vec::new();

    let mut pattern_cursor = 0;
    while pattern_cursor < pattern.len() {
        // Skip spaces
        if pattern[pattern_cursor] == b' ' {
            pattern_cursor += 1;
            continue;
        }

        // Handle wildcards
        if pattern[pattern_cursor] == b'?' {
            output.push(0xFF+1); // special value to mark the wildcard with

            // handle double wildcards, so both (0xE8 ? 0xFF) and (0xE8 ?? 0xFF)
            // are a valid syntax
            if pattern[pattern_cursor + 1] == b'?' {
                pattern_cursor += 1;
            }

            pattern_cursor += 1;
            continue;
        }

        // Change the string value to u8
        let value = hex_pair_to_u8(&pattern[pattern_cursor..=pattern_cursor + 1]).unwrap();
        output.push(value as u16);
        pattern_cursor += 2;
    }

    return output;
}

pub fn scan_naive(code: &[u8], pattern: &[u8]) -> Vec<usize> {
    let mut output: Vec<usize> = Vec::new();
    if pattern.len() <= 0 || code.len() <= 0 {
        return output;
    }

    // First pre process the pattern
    let pattern_bytes: Vec<u16> = parse_pattern_single(pattern);

    'code: for code_cursor in 0..code.len() - pattern_bytes.len() {
        let mut pattern_cursor = 0;
        while pattern_cursor < pattern_bytes.len() {
            // Wildcard, match anything
            if pattern_bytes[pattern_cursor] == 0xFF + 1 {
                pattern_cursor += 1;
                continue;
            }
            if code[code_cursor + pattern_cursor] != pattern_bytes[pattern_cursor] as u8 {
                // Didn't match, continue the outer loop
                continue 'code;
            }
            pattern_cursor += 1;
        }
        // Found a match! push it's index to the output
        output.push(code_cursor);
    }
    return output;
}