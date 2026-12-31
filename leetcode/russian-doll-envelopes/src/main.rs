// https://leetcode.com/problems/russian-doll-envelopes/description/
pub struct Solution;
impl Solution {
    pub fn max_envelopes(mut envelopes: Vec<Vec<i32>>) -> i32 {
        envelopes.sort_unstable_by_key(|e| (e[0], -e[1]));

        let mut tails: Vec<i32> = vec![];

        for envelope in envelopes {
            let pp = tails.partition_point(|&tail| envelope[1] > tail);

            if pp == tails.len() {
                tails.push(envelope[1]);
            } else {
                tails[pp] = envelope[1];
            }
        }

        tails.len() as _
    }
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        let envelopes: Vec<Vec<i32>> = vec![vec![5, 4], vec![6, 4], vec![6, 7], vec![2, 3]];
        assert_eq!(Solution::max_envelopes(envelopes), 3, "expected 3");
    }
}
