// https://leetcode.com/problems/smallest-subsequence-of-distinct-characters/description/?envType=daily-question&envId=2026-07-19
struct Solution;
#[allow(dead_code)]
impl Solution {
    pub fn smallest_subsequence(s: String) -> String {
        let mut current_chars = [0; 26];
        let mut counts = s.as_bytes().iter().fold([0; 26], |mut counts, c| {
            counts[(*c - b'a') as usize] += 1;
            counts
        });
        let mut stack = Vec::with_capacity(s.len());
        for &c in s.as_bytes() {
            let pos = (c - b'a') as usize;
            counts[pos] -= 1;
            if current_chars[pos] > 0 {
                continue;
            }

            while !stack.is_empty()
                && *stack.last().unwrap() > c
                && counts[(*stack.last().unwrap() - b'a') as usize] > 0
            {
                let popped = stack.pop().unwrap();
                current_chars[(popped - b'a') as usize] -= 1;
            }

            current_chars[pos] += 1;
            stack.push(c);
        }

        String::from_utf8(stack).unwrap()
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
        let s = "cbacdcbc".to_string();
        let expected = "acdb".to_string();

        assert_eq!(Solution::smallest_subsequence(s), expected);
    }

    #[test]
    fn test1() {
        let s = "bcabc".to_string();
        let expected = "abc".to_string();

        assert_eq!(Solution::smallest_subsequence(s), expected);
    }
}
