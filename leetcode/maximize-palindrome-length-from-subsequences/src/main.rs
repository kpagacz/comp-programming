// https://leetcode.com/problems/maximize-palindrome-length-from-subsequences/description/
pub struct Solution;
impl Solution {
    pub fn longest_palindrome(word1: String, word2: String) -> i32 {
        let (m, n) = (word1.len(), word2.len());
        let conc = word1 + &word2;
        let conc = conc.as_bytes();

        // Length of the longest palindromic subsequence in conc[i..j]
        let mut dp = vec![vec![0; m + n + 1]; m + n + 1];
        let mut best = 0;

        for i in (0..m + n).rev() {
            dp[i][i + 1] = 1;
            for j in i + 2..=m + n {
                if conc[i] == conc[j - 1] {
                    dp[i][j] = dp[i + 1][j - 1] + 2;

                    if i < m && j > m {
                        best = best.max(dp[i][j]);
                    }
                } else {
                    dp[i][j] = dp[i + 1][j].max(dp[i][j - 1]);
                }
            }
        }

        best
    }
}

fn main() {
    println!("Hello, world!");
}
