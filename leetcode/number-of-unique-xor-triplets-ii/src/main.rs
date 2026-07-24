// https://leetcode.com/problems/number-of-unique-xor-triplets-ii/description/?envType=daily-question&envId=2026-07-24
struct Solution;
#[allow(dead_code)]
impl Solution {
    pub fn unique_xor_triplets(nums: Vec<i32>) -> i32 {
        let max = *nums.iter().max().unwrap();
        let mut m = 1;
        while m <= max {
            m <<= 1;
        }

        let mut pairs = vec![false; m as usize];

        for i in 0..nums.len() {
            for j in i..nums.len() {
                let xor = nums[i] ^ nums[j];
                pairs[xor as usize] = true;
            }
        }

        let mut triples = vec![false; m as usize];
        for (pair, &exist) in pairs.iter().enumerate() {
            if !exist {
                continue;
            }

            for &num in &nums {
                let xor = pair ^ num as usize;
                triples[xor] = true;
            }
        }

        (triples
            .into_iter()
            .enumerate()
            .filter(|(_, exist)| *exist)
            .count()) as _
    }
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test0() {
        let nums = vec![1, 3];
        let expected = 2;

        assert_eq!(Solution::unique_xor_triplets(nums), expected);
    }

    #[test]
    fn test1() {
        let nums = vec![6, 7, 8, 9];
        let expected = 4;

        assert_eq!(Solution::unique_xor_triplets(nums), expected);
    }
}
