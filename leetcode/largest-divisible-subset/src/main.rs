// https://leetcode.com/problems/largest-divisible-subset/description/?envType=daily-question&envId=2025-04-06
pub struct Solution;

impl Solution {
    pub fn largest_divisible_subset(mut nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len();
        let mut dp = vec![0; n];
        let mut parent = vec![usize::MAX; n];
        nums.sort_unstable();

        for i in 0..n {
            dp[i] = 1;
            for j in 0..i {
                if nums[i] % nums[j] == 0 && dp[j] + 1 >= dp[i] {
                    dp[i] = dp[j] + 1;
                    parent[i] = j;
                }
            }
        }

        dp.into_iter()
            .enumerate()
            .max_by_key(|(_, size)| *size)
            .map(|(mut pos, _)| {
                let mut answer = vec![];
                while pos != usize::MAX {
                    answer.push(nums[pos]);
                    pos = parent[pos];
                }
                answer
            })
            .expect("There is a max, the array is not empty")
    }
}

fn main() {
    println!("Hello, world!");
}
