pub fn scan_sse2(code: &[u8], pattern: &[u8]) -> Vec<usize> {
    let mut output = Vec::new();
    if pattern.is_empty() || code.is_empty() {
        return output;
    }

    let pattern_bytes = parse_pattern_single(pattern);
    let pattern_len = pattern_bytes.len();
    if pattern_len > code.len() {
        return output;
    }

    // first non wildcard byte
    let Some(anchor) = pattern_bytes.iter().position(|&w| w != 0xFF + 1) else {
        panic!("There is no non wildcard byte wtf are you doing?");
    };

    // Fill the SSE register with our wildcard
    let anchor_vec = unsafe { _mm_set1_epi8(pattern_bytes[anchor] as i8) };
    let last_possible_start = code.len() - pattern_len;

    // the inner loop, verify the candidate

    // For SSE we can skip the anchor byte, since we already know it matches
    let verify_rest = |start: usize| (anchor+1..pattern_len).all(|i| {
        pattern_bytes[i] == 0xFF + 1 || code[start + i] == pattern_bytes[i] as u8
    });

    // For the tail loop at the end we can't, we didn't verify the anchor in there
    let verify_full = |start: usize| (0..pattern_len).all(|i| {
        pattern_bytes[i] == 0xFF + 1 || code[start + i] == pattern_bytes[i] as u8
    });

    let mut i = 0;
    while i + 16 < last_possible_start {
        // Load code block into SSE register
        let code_block = unsafe { _mm_loadu_si128(code.as_ptr().add(i + anchor) as *const __m128i) };
        // CMPEQ the code block with anchor
        let mut candidates = unsafe { _mm_movemask_epi8(_mm_cmpeq_epi8(code_block, anchor_vec)) } as u32;

        // Loop through all candidates
        while candidates != 0 {
            let start = i + candidates.trailing_zeros() as usize;
            if verify_rest(start) {
                output.push(start);
            }
            candidates &= candidates - 1;
        }
        i += 16;
    }
    // tail that doesn't fit into SSE2
    while i <= last_possible_start {
        if verify_full(i) {
            output.push(i);
        }
        i += 1;
    }
    return output
}