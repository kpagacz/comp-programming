// https://leetcode.com/problems/sequential-digits/description/?envType=daily-question&envId=2026-07-13
struct Solution;
#[allow(dead_code)]
impl Solution {
    pub fn sequential_digits(low: i32, high: i32) -> Vec<i32> {
        let mut answer = vec![];

        fn rec(current: i32, low: i32, high: i32, nums: &mut Vec<i32>) {
            if current > high || current >= 10i32.pow(9) {
                return;
            }

            if current >= low {
                nums.push(current);
            }

            let last_digit = current % 10;
            if last_digit == 9 {
                return;
            }

            rec(current * 10 + last_digit + 1, low, high, nums);
        }

        for num in 1..9 {
            rec(num, low, high, &mut answer);
        }

        answer.sort_unstable();
        answer
    }
}

fn main() {
    println!("Hello, world!");
}
