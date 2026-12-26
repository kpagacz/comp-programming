// https://leetcode.com/problems/regular-expression-matching/description/
pub struct Solution;
impl Solution {
    pub fn is_match(s: String, p: String) -> bool {
        let (s, p) = (s.as_bytes(), p.as_bytes());
        let (m, n) = (s.len(), p.len());
        let mut dp = vec![vec![false; n + 1]; m + 1];
        dp[0][0] = true;

        // transitions the same as in wildcard pattern matching
        for i in 0..=m {
            for j in 0..=n {
                if i > 0 && j > 0 {
                    if p[j - 1] == b'.' || s[i - 1] == p[j - 1] {
                        dp[i][j] |= dp[i - 1][j - 1];
                    }
                    if p[j - 1] == b'*' {
                        dp[i][j] |= dp[i][j - 2];
                        dp[i][j] |= dp[i - 1][j] && (s[i - 1] == p[j - 2] || p[j - 2] == b'.');
                    }
                } else if j > 0 && p[j - 1] == b'*' {
                    dp[i][j] |= dp[i][j - 2];
                }
            }
        }

        dp[m][n]
    }
}

fn main() {
    println!("Hello, world!");
}
