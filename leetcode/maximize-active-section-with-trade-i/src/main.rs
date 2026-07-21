// https://leetcode.com/problems/maximize-active-section-with-trade-i/description/?envType=daily-question&envId=2026-07-21
struct Solution;
#[allow(dead_code)]
impl Solution {
    pub fn max_active_sections_after_trade(s: String) -> i32 {
        let ones_count = s.as_bytes().iter().filter(|c| **c == b'1').count() as i32;
        let mut zero_block_lengths = Vec::default();
        let mut it = 0;
        let s = s.as_bytes();
        while it < s.len() {
            let start = it;
            while it < s.len() && s[start] == s[it] {
                it += 1;
            }

            if s[start] == b'0' {
                zero_block_lengths.push(it - start);
            }
        }

        zero_block_lengths.sort_unstable();

        if zero_block_lengths.len() < 2 {
            ones_count
        } else {
            let mut best_gain = 0;
            for j in 0..zero_block_lengths.len() - 1 {
                best_gain = best_gain.max(zero_block_lengths[j] + zero_block_lengths[j + 1]);
            }
            ones_count + best_gain as i32
        }
    }
}

fn main() {
    println!("Hello, world!");
}
