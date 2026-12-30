// https://leetcode.com/problems/number-of-longest-increasing-subsequence/description/
pub struct Solution;
impl Solution {
    pub fn find_number_of_lis(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let mut dp = vec![(1, 1); n];

        for i in 0..n {
            for j in 0..i {
                if nums[i] > nums[j] {
                    if dp[j].0 + 1 > dp[i].0 {
                        dp[i] = (dp[j].0 + 1, dp[j].1);
                    } else if dp[j].0 + 1 == dp[i].0 {
                        dp[i] = (dp[j].0 + 1, dp[i].1 + dp[j].1);
                    }
                }
            }
        }

        let max = *dp.iter().max_by_key(|(l, _)| *l).unwrap();
        dp.into_iter()
            .filter_map(|(l, c)| (l == max.0).then_some(c))
            .sum()
    }

    pub fn find_number_of_lis_nlogn(nums: Vec<i32>) -> i32 {
        let mut piles: Vec<Vec<(i32, i32)>> = vec![];

        for x in nums {
            let pp = piles.partition_point(|pile| {
                pile.last()
                    .expect("If pile exists, there's a value on which the sequence ends")
                    .0
                    < x
            });

            let count = if pp == 0 {
                1
            } else {
                let sequences_pp = piles[pp - 1].partition_point(|(val, _)| *val >= x);
                let skipped = if sequences_pp == 0 {
                    0
                } else {
                    piles[pp - 1][sequences_pp - 1].1
                };
                piles[pp - 1].last().unwrap().1 - skipped
            };

            if pp == piles.len() {
                piles.push(vec![(x, count)]);
            } else {
                let total = piles[pp].last().unwrap().1;
                piles[pp].push((x, total + count));
            }
        }

        piles
            .last()
            .expect("There's at least one sequence")
            .last()
            .expect("There's at least one sequence")
            .1
    }
}
fn main() {
    println!("Hello, world!");
}
