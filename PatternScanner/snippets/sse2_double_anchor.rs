pub fn scan_sse2_double_anchor(code: &[u8], pattern: &[u8]) -> Vec<usize> {
    let mut output = Vec::new();
    if pattern.is_empty() || code.is_empty() {
        return output;
    }

    let (wildcard_mask, pattern_mask) = parse_pattern_split(pattern);
    let pattern_len = pattern_mask.len();
    if pattern_len > code.len() {
        return output;
    }

    // first non wildcard byte
    let Some(anchor_first) = wildcard_mask.iter().position(|&w| w != 0) else {
        panic!("There is no non wildcard byte wtf are you doing?");
    };
    let anchor_last = wildcard_mask.iter().rposition(|&w| w != 0).unwrap();

    let first_anchor_vec = unsafe { _mm_set1_epi8(pattern_mask[anchor_first] as i8) };
    let last_anchor_vec = unsafe { _mm_set1_epi8(pattern_mask[anchor_last] as i8) };
    let last_possible_start = code.len() - pattern_len;

    let verify_rest = |start: usize| {
        (anchor_first+1..anchor_last).all(|i| code[start + i] & wildcard_mask[i] == pattern_mask[i])
    };
    let verify_all = |start: usize| { 
        (0..pattern_len).all(|i| code[start + i] & wildcard_mask[i] == pattern_mask[i])
    };

    let mut i = 0;
    while i + 16 < last_possible_start {
        let first_code_block = unsafe {
            _mm_loadu_si128(code.as_ptr().add(i + anchor_first) as *const __m128i)
        };
        let last_code_block = unsafe {
            _mm_loadu_si128(code.as_ptr().add(i + anchor_last) as *const __m128i)
        };
        
        let first_eq = unsafe { _mm_cmpeq_epi8(first_code_block, first_anchor_vec) };
        let last_eq = unsafe { _mm_cmpeq_epi8(last_code_block, last_anchor_vec) };
        
        let mut hits = unsafe { _mm_movemask_epi8(_mm_and_si128(first_eq, last_eq)) } as u32;

        while hits != 0 {
            let start = i + hits.trailing_zeros() as usize;
            if verify_rest(start) {
                output.push(start);
            }
            hits &= hits - 1;
        }
        i += 16;
    }

    // tail that doesn't fit into SSE2
    while i <= last_possible_start {
        if verify_all(i) {
            output.push(i);
        }
        i += 1;
    }
    output
}