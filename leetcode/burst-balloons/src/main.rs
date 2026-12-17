// https://leetcode.com/problems/burst-balloons/description/
struct Solution;

#[allow(dead_code)]
impl Solution {
    pub fn max_coins(mut nums: Vec<i32>) -> i32 {
        nums.insert(0, 1);
        nums.push(1);
        let n = nums.len();
        let mut dp = vec![vec![0; n]; n];

        for gap in 2..n {
            for start in 0..n - gap {
                let end = start + gap;
                for k in start + 1..end {
                    dp[start][end] = dp[start][end]
                        .max(dp[start][k] + dp[k][end] + nums[start] * nums[k] * nums[end]);
                }
            }
        }

        dp[0][n - 1]
    }
}

fn main() {
    println!("Hello, world!");
}
