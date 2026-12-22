// https://leetcode.com/problems/distinct-subsequences/description/
struct Solution;
#[allow(dead_code)]
impl Solution {
    pub fn num_distinct(s: String, t: String) -> i32 {
        let (s, t) = (s.as_bytes(), t.as_bytes());
        let (m, n) = (s.len(), t.len());

        // After processing s[0..i]: dp[j] = number of ways to pick t[0..j] from s[0..i].
        // j runs downwards so dp[j - 1] still holds the previous row's value.
        let mut dp = vec![0i32; n + 1];
        dp[0] = 1;

        for i in 1..=m {
            for j in (1..=n).rev() {
                if s[i - 1] == t[j - 1] {
                    dp[j] = dp[j].wrapping_add(dp[j - 1]);
                }
            }
        }

        dp[n]
    }
}

fn main() {
    println!("Hello, world!");
}
