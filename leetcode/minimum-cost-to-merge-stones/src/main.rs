// https://leetcode.com/problems/minimum-cost-to-merge-stones/description/
struct Solution;
#[allow(dead_code)]
impl Solution {
    pub fn merge_stones(stones: Vec<i32>, k: i32) -> i32 {
        let k = k as usize;
        let n = stones.len();
        if !(n - 1).is_multiple_of(k - 1) {
            return -1;
        }

        let mut pre = vec![0];
        for &stone in &stones {
            pre.push(*pre.last().unwrap() + stone);
        }

        let mut dp = vec![vec![0; n]; n];

        for length in 2..=n {
            for start in 0..=n - length {
                let end = start + length - 1;
                dp[start][end] = i32::MAX;

                for k in (start..end).step_by(k - 1) {
                    dp[start][end] = dp[start][end].min(dp[start][k] + dp[k + 1][end]);
                }

                if (end - start).is_multiple_of(k - 1) {
                    dp[start][end] += pre[end + 1] - pre[start];
                }
            }
        }

        dp[0][n - 1]
    }
}

fn main() {
    println!("Hello, world!");
}
