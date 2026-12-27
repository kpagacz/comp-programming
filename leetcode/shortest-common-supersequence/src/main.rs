// https://leetcode.com/problems/shortest-common-supersequence/description/
pub struct Solution;
impl Solution {
    pub fn shortest_common_supersequence(str1: String, str2: String) -> String {
        let (s1, s2) = (str1.as_bytes(), str2.as_bytes());
        let (m, n) = (s1.len(), s2.len());
        // The usual LCS table
        // dp[i][j] = the length of the longest common subsequence of s1[..i] an s2[..j]
        let mut dp = vec![vec![0; n + 1]; m + 1];

        for i in 0..=m {
            for j in 0..=n {
                if i > 0 && j > 0 && s1[i - 1] == s2[j - 1] {
                    dp[i][j] = dp[i][j].max(dp[i - 1][j - 1] + 1);
                }
                if i > 0 {
                    dp[i][j] = dp[i][j].max(dp[i - 1][j]);
                }
                if j > 0 {
                    dp[i][j] = dp[i][j].max(dp[i][j - 1]);
                }
            }
        }

        // Backwards walk
        let mut answer = Vec::with_capacity(m + n);
        let (mut row, mut col) = (m, n);

        while row > 0 && col > 0 {
            // The idea is that every move we try to maximize
            // the LCS because the length of the shortest common supersequence
            // is m + n - LCS. So maximizing LCS, will minimize the whole
            // expression and minimize the supersequence.
            if s1[row - 1] == s2[col - 1] {
                answer.push(s1[row - 1]);
                row -= 1;
                col -= 1;
            } else if dp[row - 1][col] > dp[row][col - 1] {
                answer.push(s1[row - 1]);
                row -= 1;
            } else {
                answer.push(s2[col - 1]);
                col -= 1;
            }
        }

        answer.extend(s1[..row].iter().rev());
        answer.extend(s2[..col].iter().rev());
        answer.reverse();

        String::from_utf8(answer).unwrap()
    }
}

fn main() {
    println!("Hello, world!");
}
