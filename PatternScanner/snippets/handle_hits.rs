#[cold]
#[inline(never)]
fn handle_hits(
    code: &[u8],
    wildcard_mask: &[u8],
    pattern_mask: &[u8],
    anchor_first: usize,
    anchor_last: usize,
    i: usize,
    mut hits: u32,
    output: &mut Vec<usize>,
) {
    while hits != 0 {
        let start = i + hits.trailing_zeros() as usize;
        let matched = (anchor_first + 1..anchor_last)
            .all(|j| code[start + j] & wildcard_mask[j] == pattern_mask[j]);
        if matched {
            output.push(start);
        }
        hits &= hits - 1;
    }
}