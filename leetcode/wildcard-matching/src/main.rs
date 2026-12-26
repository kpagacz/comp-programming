// https://leetcode.com/problems/wildcard-matching/description/
struct Solution;
#[allow(dead_code)]
impl Solution {
    pub fn is_match(s: String, p: String) -> bool {
        let (s, p) = (s.as_bytes(), p.as_bytes());
        let n = p.len();
        // dp[i][j] whether pattern p[..=j] matches s[..=i]
        // Transition
        // dp[i][j]:
        // * match p[j]
        //      ? -> dp[i-1][j-1]
        //      * -> {
        //         dp[i][j-1] || dp[i-1][j]
        //      }
        //      c -> if s[i] == c, dp[i-1][j-1] else false

        let mut dp = vec![false; n + 1];
        dp[0] = true;

        for i in 1..=n {
            dp[i] = dp[i - 1] && p[i - 1] == b'*';
        }

        for &c in s {
            let mut diag = dp[0];
            dp[0] = false;

            for j in 1..=n {
                let up = dp[j];
                dp[j] = match p[j - 1] {
                    b'*' => up || dp[j - 1],
                    b'?' => diag,
                    pc => pc == c && diag,
                };
                diag = up;
            }
        }

        dp[n]
    }
}

fn main() {
    println!("Hello, world!");
}
