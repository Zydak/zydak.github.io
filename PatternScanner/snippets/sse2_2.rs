fn parse_pattern_split(pattern: &[u8]) -> (Vec<u8>, Vec<u8>) {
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

let (wildcard_mask, pattern_mask) = parse_pattern_split(pattern);

...

let verify_rest = |start: usize| {
    let mut pattern_cursor = 0;
    while pattern_cursor < pattern_mask.len()
    {
        let pattern_mask_vec = unsafe {
            _mm_loadu_si128(pattern_mask.as_ptr().add(pattern_cursor) as *const __m128i)
        };
        let wildcard_mask_vec = unsafe {
            _mm_loadu_si128(wildcard_mask.as_ptr().add(pattern_cursor) as *const __m128i)
        };

        let code_vec = unsafe {
            _mm_loadu_si128(code.as_ptr().add(start + pattern_cursor) as *const __m128i )
        };
        let wildcard_and = unsafe { _mm_and_si128(code_vec, wildcard_mask_vec) };
        let eq = unsafe { _mm_cmpeq_epi8(wildcard_and, pattern_mask_vec) };

        if unsafe { _mm_movemask_epi8(eq) != 0xFFFF } { return false };

        pattern_cursor += 16;
    }
    return true;
};

let verify_full = |start: usize| (0..pattern_len).all(|i| code[start + i] & wildcard_mask[i] == pattern_mask[i]);