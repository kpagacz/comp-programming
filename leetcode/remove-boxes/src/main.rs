// https://leetcode.com/problems/remove-boxes/description/
struct Solution;
#[allow(dead_code)]
impl Solution {
    pub fn remove_boxes(boxes: Vec<i32>) -> i32 {
        let n = boxes.len();
        let mut dp = vec![vec![vec![0; n]; n]; n + 1];

        for gap in 1..=n {
            for start in 0..=n - gap {
                let end = start + gap - 1;

                for c in 0..=start {
                    dp[start][end][c] = (c + 1).pow(2) + dp[start + 1][end][0];

                    for k in start + 1..=end {
                        if boxes[k] == boxes[start] {
                            dp[start][end][c] =
                                dp[start][end][c].max(dp[start + 1][k - 1][0] + dp[k][end][c + 1]);
                        }
                    }
                }
            }
        }

        dp[0][n - 1][0] as _
    }
}

fn main() {
    println!("Hello, world!");
}
