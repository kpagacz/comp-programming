// https://leetcode.com/problems/minimum-score-triangulation-of-polygon/description/?envType=daily-question&envId=2025-09-29
struct Solution;

#[allow(dead_code)]
impl Solution {
    pub fn min_score_triangulation(values: Vec<i32>) -> i32 {
        let n = values.len();
        // dp[i][j] is the min score triangulation of the polygon containing
        // vertices between i and j (inclusive).
        // So the answer is dp[0][n-1]
        let mut dp = vec![vec![0i32; n]; n];

        for gap in 2..n {
            for start in 0..n - gap {
                let end = start + gap;
                dp[start][end] = i32::MAX;
                for k in start + 1..end {
                    dp[start][end] = dp[start][end]
                        .min(dp[start][k] + dp[k][end] + values[start] * values[end] * values[k]);
                }
            }
        }

        dp[0][n - 1]
    }
}

fn main() {
    println!("Hello, world!");
}
