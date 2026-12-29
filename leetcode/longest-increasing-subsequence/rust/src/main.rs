// https://leetcode.com/problems/longest-increasing-subsequence/description/
pub struct Solution;

impl Solution {
    pub fn length_of_lis(nums: Vec<i32>) -> i32 {
        let mut dp = vec![1; nums.len()];
        let n = dp.len();
        for i in 0..n {
            for j in 0..i {
                if nums[i] > nums[j] {
                    dp[i] = dp[i].max(dp[j] + 1);
                }
            }
        }
        dp.into_iter().max().unwrap()
    }

    pub fn length_of_lis_smarter(nums: Vec<i32>) -> i32 {
        let mut arr = Vec::with_capacity(nums.len());
        for num in nums {
            let pp = arr.partition_point(|&x| x < num);
            if pp == arr.len() {
                arr.push(num);
            } else {
                arr[pp] = num;
            }
        }
        arr.len() as _
    }
}

fn main() {
    println!("Hello, world!");
}
