// https://leetcode.com/problems/minimum-score-of-a-path-between-two-cities/description/?envType=daily-question&envId=2026-07-04
struct Solution;

#[derive(Debug)]
struct Dsu {
    parents: Vec<usize>,
    scores: Vec<i32>,
}
impl Dsu {
    fn new(size: usize) -> Self {
        Self {
            parents: (0..=size).collect(),
            scores: vec![i32::MAX; size + 1],
        }
    }

    fn root(&mut self, node: usize) -> usize {
        let mut it = node;
        while self.parents[it] != it {
            it = self.parents[it];
        }

        self.parents[node] = it;
        self.scores[it] = self.scores[it].min(self.scores[node]);
        self.parents[node]
    }

    fn join(&mut self, a: usize, b: usize, distance: i32) {
        let first_root = self.root(a);
        let second_root = self.root(b);

        if first_root != second_root {
            self.parents[first_root] = second_root;
        }
        self.scores[second_root] = self.scores[second_root]
            .min(self.scores[first_root])
            .min(distance);
    }

    fn min_distance(&mut self) -> i32 {
        let root = self.root(1);
        self.scores[root]
    }
}

#[allow(dead_code)]
impl Solution {
    pub fn min_score(n: i32, roads: Vec<Vec<i32>>) -> i32 {
        let mut dsu = Dsu::new(n as usize);
        for road in roads {
            if let &[a, b, distance, ..] = &road[..] {
                dsu.join(a as usize, b as usize, distance);
            }
        }
        dsu.min_distance()
    }
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let n = 4;
        let roads = vec![vec![1, 2, 9], vec![2, 3, 6], vec![2, 4, 5], vec![1, 4, 7]];
        let expected = 5;
        assert_eq!(Solution::min_score(n, roads), expected);
    }

    #[test]
    fn test2() {
        let n = 4;
        let roads = vec![vec![1, 2, 2], vec![1, 3, 4], vec![3, 4, 7]];
        let expected = 2;
        assert_eq!(Solution::min_score(n, roads), expected);
    }

    #[test]
    fn test3() {
        let n = 2;
        let roads = vec![vec![1, 2, 8]];
        let expected = 8;
        assert_eq!(Solution::min_score(n, roads), expected);
    }

    #[test]
    fn test4() {
        let n = 6;
        let roads = vec![
            vec![4, 5, 7468],
            vec![6, 2, 7173],
            vec![6, 3, 8365],
            vec![2, 3, 7674],
            vec![5, 6, 7852],
            vec![1, 2, 8547],
            vec![2, 4, 1885],
            vec![2, 5, 5192],
            vec![1, 3, 4065],
            vec![1, 4, 7357],
        ];
        let expected = 1885;
        assert_eq!(Solution::min_score(n, roads), expected);
    }
}
