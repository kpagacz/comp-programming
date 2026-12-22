// https://leetcode.com/problems/count-different-palindromic-subsequences/description/
struct Solution;
#[allow(dead_code)]
impl Solution {
    pub fn count_palindromic_subsequences(s: String) -> i32 {
        const MOD: i64 = 10i64.pow(9) + 7;
        let s = s.as_bytes();
        let n = s.len();

        // Precompute prev and next
        // next[pos][k] = the index i >= pos such that s[i] == b'a' + k
        const LETTERS: [u8; 4] = [b'a', b'b', b'c', b'd'];
        let id_of = |c: &u8| (*c - b'a') as usize;
        let mut next = vec![[usize::MAX; LETTERS.len()]; n];
        let mut mem = [usize::MAX, usize::MAX, usize::MAX, usize::MAX];
        for (pos, c) in s.iter().enumerate().rev() {
            mem[id_of(c)] = pos;
            next[pos] = mem;
        }
        mem = [usize::MAX, usize::MAX, usize::MAX, usize::MAX];
        let mut prev = vec![[usize::MAX; LETTERS.len()]; n];
        for (pos, c) in s.iter().enumerate() {
            mem[id_of(c)] = pos;
            prev[pos] = mem;
        }

        let mut dp = vec![vec![0i64; n]; n];

        for gap in 1..=n {
            for start in 0..=n - gap {
                let end = start + gap - 1;

                for letter in 0..LETTERS.len() {
                    dp[start][end] += match (next[start][letter], prev[end][letter]) {
                        (usize::MAX, _) | (_, usize::MAX) => 0,
                        (k, l) if k > l => 0,
                        (k, l) if k == l => 1,
                        (k, l) => 1 + 1 + dp[k + 1][l - 1],
                    };
                    dp[start][end] %= MOD;
                }
            }
        }

        dp[0][n - 1] as _
    }
}

fn main() {
    println!("Hello, world!");
}
