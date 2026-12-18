// https://leetcode.com/problems/strange-printer/description/
struct Solution;

#[allow(dead_code)]
impl Solution {
    pub fn strange_printer(s: String) -> i32 {
        let s = s.as_bytes();
        let n = s.len();
        let mut dp = vec![vec![0; n]; n];
        for i in 0..n {
            dp[i][i] = 1;
        }

        for gap in 1..n {
            for start in 0..n - gap {
                let end = start + gap;
                dp[start][end] = 1 + dp[start + 1][end];
                for k in start + 1..=end {
                    if s[k] == s[start] {
                        dp[start][end] = dp[start][end].min(dp[start + 1][k - 1] + dp[k][end]);
                    }
                }
            }
        }
        dp[0][n - 1]
    }
}

fn main() {
    println!("Hello, world!");
}
