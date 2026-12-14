use std::arch::x86_64::*;
use std::hint::black_box;
use std::time::Instant;

#[target_feature(enable = "avx2")]
unsafe fn read_all(buf: &[u8]) -> __m256i {
    let p = buf.as_ptr();
    let mut a0 = _mm256_setzero_si256();
    let mut a1 = _mm256_setzero_si256();
    let mut a2 = _mm256_setzero_si256();
    let mut a3 = _mm256_setzero_si256();
    let mut i = 0;
    while i + 128 <= buf.len() {
        a0 = _mm256_xor_si256(a0, _mm256_loadu_si256(p.add(i) as *const __m256i));
        a1 = _mm256_xor_si256(a1, _mm256_loadu_si256(p.add(i + 32) as *const __m256i));
        a2 = _mm256_xor_si256(a2, _mm256_loadu_si256(p.add(i + 64) as *const __m256i));
        a3 = _mm256_xor_si256(a3, _mm256_loadu_si256(p.add(i + 96) as *const __m256i));
        i += 128;
    }
    _mm256_xor_si256(_mm256_xor_si256(a0, a1), _mm256_xor_si256(a2, a3))
}

fn main() {
    let buf = std::fs::read("PUKEY.exe").unwrap(); // 145MB sample
    let data_size_mb = buf.len() as f64 / 1024.0 / 1024.0;
    let mut best = f64::MAX;
    for _ in 0..20 {
        let t = Instant::now();
        let r = unsafe { read_all(black_box(&code)) };
        black_box(r);
        best = best.min(t.elapsed().as_nanos() as f64);
    }
    println!("MAX POSSIBLE SPEED: {:.2} ms, {:.2} GB/s", best / 1e6, data_size_mb / (best / 1e6));
}