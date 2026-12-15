// https://leetcode.com/problems/minimum-cost-to-cut-a-stick/description/
struct Solution {}

#[allow(dead_code)]
impl Solution {
    pub fn min_cost(n: i32, mut cuts: Vec<i32>) -> i32 {
        cuts.insert(0, 0);
        cuts.push(n);
        cuts.sort_unstable();

        let l = cuts.len();
        let mut dp = vec![vec![0; l]; l];

        for gap in 2..l {
            for start in 0..l - gap {
                let end = start + gap;
                dp[start][end] = i32::MAX;
                for k in start + 1..end {
                    dp[start][end] =
                        dp[start][end].min(dp[start][k] + dp[k][end] + cuts[end] - cuts[start]);
                }
            }
        }

        dp[0][l - 1]
    }
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() {
        let n = 7;
        let cuts = vec![1, 3, 4, 5];
        assert_eq!(16, Solution::min_cost(n, cuts))
    }
}
