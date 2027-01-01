// https://leetcode.com/problems/minimum-operations-to-make-the-array-k-increasing/description/
pub struct Solution;
impl Solution {
    pub fn k_increasing(arr: Vec<i32>, k: i32) -> i32 {
        let k = k as usize;
        fn count_changed_elements(arr: &[i32], offset: usize, step: usize) -> usize {
            // Just find longest non-decreasing sequence from elements
            // of arr that are spaced out by k and offset from 0 by offset
            // The answer is number of elements - longest non-decreasing sequence

            let mut tails = vec![];
            let mut count = 0;
            for i in (offset..arr.len()).step_by(step) {
                let x = arr[i];
                let pp = tails.partition_point(|&tail| x >= tail);
                if pp == tails.len() {
                    tails.push(x);
                } else {
                    tails[pp] = x;
                }
                count += 1;
            }

            count - tails.len()
        }

        (0..k)
            .map(|offset| count_changed_elements(&arr, offset, k))
            .sum::<usize>() as _
    }
}

fn main() {
    println!("Hello, world!");
}
