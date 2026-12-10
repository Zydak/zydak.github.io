fn parse_pattern(pattern: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut wildcard_mask: Vec<u8> = Vec::new();
    let mut pattern_mask: Vec<u8> = Vec::new();

    let mut pattern_cursor = 0;
    while pattern_cursor < pattern.len() {
        if pattern[pattern_cursor] == b' ' {
            pattern_cursor += 1;
            continue;
        }

        if pattern[pattern_cursor] == b'?' {
            wildcard_mask.push(0);
            pattern_mask.push(0);

            if pattern[pattern_cursor + 1] == b'?' {
                pattern_cursor += 1;
            }

            pattern_cursor += 1;
            continue;
        }

        let value = hex_pair_to_u8(&pattern[pattern_cursor..=pattern_cursor + 1]).unwrap();
        pattern_mask.push(value);
        wildcard_mask.push(0xFF);
        pattern_cursor += 2;
    }

    return (wildcard_mask, pattern_mask);
}

pub fn scan_mask(code: &[u8], pattern: &[u8]) -> Vec<usize> {
    let mut output = Vec::new();
    if pattern.len() <= 0 || code.len() <= 0 {
        return output;
    }

    let (wildcard_mask, pattern_mask) = parse_pattern(&pattern);

    if pattern_mask.len() > code.len() {
        return output;
    }

    let mut code_cursor = 0;
    'code: while code_cursor <= code.len() - pattern_mask.len() {
        let mut pattern_cursor = 0;
        while pattern_cursor < pattern_mask.len() {
            if (code[code_cursor + pattern_cursor] & wildcard_mask[pattern_cursor])
                != pattern_mask[pattern_cursor]
            {
                code_cursor += 1;
                continue 'code;
            }
            pattern_cursor += 1;
        }
        output.push(code_cursor);
        code_cursor += 1;
    }

    return output;
}