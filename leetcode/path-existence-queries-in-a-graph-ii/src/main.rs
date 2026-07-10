// https://leetcode.com/problems/path-existence-queries-in-a-graph-ii/description/?envType=daily-question&envId=2026-07-10
struct Solution;
#[allow(dead_code)]
impl Solution {
    // The below gets TLE on the largest example
    // What it is missing is creating the sparse jump table
    // and doing the binary search on the number of jumps in this table
    pub fn path_existence_queries(
        n: i32,
        nums: Vec<i32>,
        max_diff: i32,
        queries: Vec<Vec<i32>>,
    ) -> Vec<i32> {
        let n = n as usize;
        let mut nodes = (0..n).collect::<Vec<_>>();
        nodes.sort_by_key(|node| nums[*node]);
        let mut index_map = vec![0usize; nodes.len()];
        for (pos, &node) in nodes.iter().enumerate() {
            index_map[node] = pos;
        }
        dbg!(format!("Nodes: {nodes:?}"));
        dbg!(format!("Nums: {nums:?}"));
        dbg!(format!("Max diff {max_diff}"));

        let mut answer = Vec::with_capacity(queries.len());
        'outer: for query in queries {
            if let [first, second, ..] = query[..] {
                let (mut first, mut second) = (first as usize, second as usize);
                if nums[first].cmp(&nums[second]).then(first.cmp(&second))
                    == std::cmp::Ordering::Greater
                {
                    std::mem::swap(&mut first, &mut second)
                }
                if first == second {
                    answer.push(0);
                    continue;
                }
                dbg!(format!("Query: [{first}, {second}]"));
                // Assumption: nums[first] <= nums[second]
                let mut it = index_map[first];
                let mut jumps = 0;
                loop {
                    let next = nums[nodes[it]] + max_diff;
                    let pp = nodes[it..].partition_point(|&node| nums[node] <= next);
                    dbg!(format!("it: {it}"));
                    dbg!(format!("pp: {pp}"));
                    if pp == 1 {
                        // Cannot jump because the 1st element in nodes[it..]
                        // is larger than nums[it] + max_diff
                        answer.push(-1);
                        continue 'outer;
                    } else {
                        // Can jump
                        // pp is the first element not reachable from it
                        // So we need to increment it by pp - 1,
                        // because we maintain that nums[it] is reachable
                        // with <jumps> jumps.
                        jumps += 1;
                        it += pp - 1;
                    }
                    if nums[nodes[it]] >= nums[second] {
                        break;
                    }
                }
                answer.push(jumps);
            }
        }

        answer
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
        let n = 5;
        let nums = [1, 8, 3, 4, 2];
        let max_diff = 3;
        let queries = [[0, 3], [2, 4]];
        let expected = [1, 1];
        let nums = nums.to_vec();
        let queries: Vec<_> = queries.into_iter().map(|query| query.to_vec()).collect();
        let expected = expected.to_vec();

        assert_eq!(
            Solution::path_existence_queries(n, nums, max_diff, queries),
            expected
        );
    }

    #[test]
    fn test1() {
        let n = 5;
        let nums = [5, 3, 1, 9, 10];
        let max_diff = 2;
        let queries = [[0, 1], [0, 2], [2, 3], [4, 3]];
        let expected = [1, 2, -1, 1];
        let nums = nums.to_vec();
        let queries: Vec<_> = queries.into_iter().map(|query| query.to_vec()).collect();
        let expected = expected.to_vec();

        assert_eq!(
            Solution::path_existence_queries(n, nums, max_diff, queries),
            expected
        );
    }

    #[test]
    fn test2() {
        let n = 3;
        let nums = [3, 6, 1];
        let max_diff = 1;
        let queries = [[0, 0], [0, 1], [1, 2]];
        let expected = [0, -1, -1];
        let nums = nums.to_vec();
        let queries: Vec<_> = queries.into_iter().map(|query| query.to_vec()).collect();
        let expected = expected.to_vec();

        assert_eq!(
            Solution::path_existence_queries(n, nums, max_diff, queries),
            expected
        );
    }

    #[test]
    fn test3() {
        let n = 2;
        let nums = [15, 15];
        let max_diff = 18;
        let queries = [[0, 0], [1, 1], [1, 0]];
        let expected = [0, 0, 1];
        let nums = nums.to_vec();
        let queries: Vec<_> = queries.into_iter().map(|query| query.to_vec()).collect();
        let expected = expected.to_vec();

        assert_eq!(
            Solution::path_existence_queries(n, nums, max_diff, queries),
            expected
        );
    }

    #[test]
    fn test4() {
        let n = 2;
        let nums = [18, 4];
        let max_diff = 20;
        let queries = [[1, 0]];
        let expected = [1];
        let nums = nums.to_vec();
        let queries: Vec<_> = queries.into_iter().map(|query| query.to_vec()).collect();
        let expected = expected.to_vec();

        assert_eq!(
            Solution::path_existence_queries(n, nums, max_diff, queries),
            expected
        );
    }
}
