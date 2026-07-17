// https://leetcode.com/problems/sorted-gcd-pair-queries/description/?envType=daily-question&envId=2026-07-17
struct Solution;
#[allow(dead_code)]
impl Solution {
    pub fn gcd_values(nums: Vec<i32>, queries: Vec<i64>) -> Vec<i32> {
        // no of all pairs is nums.len() * (nums.len() - 1) / 2
        // How to count the number of pairs that have GCD of g?
        // ith gcd is between 1 and max(nums)

        let max = *nums.iter().max().unwrap() as usize;
        let mut count = vec![0; max + 1];
        for num in nums {
            count[num as usize] += 1;
        }

        for i in 1..=max {
            let mut j = i * 2;
            while j <= max {
                count[i] += count[j];
                j += i;
            }
        }

        for count in count.iter_mut() {
            *count = *count * (*count - 1) / 2;
        }

        for i in (1..=max).rev() {
            let mut j = 2 * i;
            while j <= max {
                count[i] -= count[j];
                j += i;
            }
        }

        // Make a prefix sum
        for i in 1..=max {
            count[i] += count[i - 1];
        }

        let mut answer = Vec::default();
        for query in queries {
            let query = (query + 1) as usize;
            let pp = count.partition_point(|x| *x < query);
            answer.push(pp as i32);
        }
        answer
    }
}

fn main() {
    println!("Hello, world!");
}
