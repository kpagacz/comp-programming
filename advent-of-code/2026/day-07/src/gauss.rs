//! Solving the Between relations the union-find cannot solve with Gaussian elimination.
//!
//! Every group (union-find root) gets one unknown: its root position. Node positions
//! are `root + delta`, so each `M is between P and Q` (`2M - P - Q = 0`) becomes
//!
//!     2·r_M - r_P - r_Q = -2·δ_M + δ_P + δ_Q
//!
//! plus one anchor row pinning ORIGIN's group: `r_origin_root = -δ_ORIGIN`
//! (ORIGIN's position is 0). x and y share the coefficients, so they are just two
//! right-hand-side columns.
//!
//! Only the Betweens the union-find left in `unprocessed_between` become rows: the
//! ones it resolved are already encoded in the groups.
use std::collections::HashMap;

use super::ItemLocator;

const EPS: f64 = 1e-9;

/// Brings `matrix` (rows of `n_vars` coefficients followed by right-hand-side columns)
/// to reduced row echelon form in place. Returns, per variable column, the row holding
/// its pivot, or `None` if the variable is free.
pub fn rref(matrix: &mut [Vec<f64>], n_vars: usize) -> Vec<Option<usize>> {
    let mut pivot_of_col = vec![None; n_vars];
    let mut pivot_row = 0;

    for col in 0..n_vars {
        if pivot_row == matrix.len() {
            break;
        }
        // Partial pivoting: the largest |value| keeps f64 errors small.
        let best = (pivot_row..matrix.len())
            .max_by(|&a, &b| matrix[a][col].abs().total_cmp(&matrix[b][col].abs()))
            .unwrap();
        if matrix[best][col].abs() < EPS {
            continue; // free variable
        }
        matrix.swap(best, pivot_row);

        let pivot = matrix[pivot_row][col];
        matrix[pivot_row].iter_mut().for_each(|v| *v /= pivot);

        let pivot_values = matrix[pivot_row].clone();
        for (i, row) in matrix.iter_mut().enumerate() {
            if i == pivot_row || row[col].abs() < EPS {
                continue;
            }
            let factor = row[col];
            row.iter_mut()
                .zip(&pivot_values)
                .for_each(|(v, p)| *v -= factor * p);
        }

        pivot_of_col[col] = Some(pivot_row);
        pivot_row += 1;
    }

    pivot_of_col
}

impl<'a> ItemLocator<'a> {
    /// Like `find`, but also uses the Between relations that never collapsed to two groups.
    ///
    /// Returns `None` if the input does not determine `target`.
    pub fn locate_with_elimination(
        &mut self,
        target: &str,
    ) -> Option<(isize, isize)> {
        if !self.unprocessed_offsets.is_empty() {
            self.process_offset();
        }
        if !self.unprocessed_between.is_empty() {
            self.process_between();
        }

        // One column per group that shows up anywhere.
        let mut col_of_root: HashMap<usize, usize> = HashMap::new();
        let mut column = |root: usize| {
            let next = col_of_root.len();
            *col_of_root.entry(root).or_insert(next)
        };

        // Sparse rows first: (coefficients, rhs_x, rhs_y). Columns are known only at the end.
        let mut rows: Vec<(Vec<(usize, f64)>, f64, f64)> = Vec::new();

        let (origin_root, origin_delta) = self.root("ORIGIN");
        rows.push((
            vec![(column(origin_root), 1.0)],
            -origin_delta.0 as f64,
            -origin_delta.1 as f64,
        ));

        // Cloned because `root` needs `&mut self`.
        for (midpoint, first, second) in self.unprocessed_between.clone() {
            let (m_root, m_delta) = self.root(midpoint);
            let (p_root, p_delta) = self.root(first);
            let (q_root, q_delta) = self.root(second);
            rows.push((
                vec![
                    (column(m_root), 2.0),
                    (column(p_root), -1.0),
                    (column(q_root), -1.0),
                ],
                (-2 * m_delta.0 + p_delta.0 + q_delta.0) as f64,
                (-2 * m_delta.1 + p_delta.1 + q_delta.1) as f64,
            ));
        }

        let (target_root, target_delta) = self.root(target);
        let target_col = *col_of_root.get(&target_root)?; // no equation mentions its group

        // Dense matrix: n_vars coefficient columns, then rhs_x, rhs_y.
        let n_vars = col_of_root.len();
        let mut matrix: Vec<Vec<f64>> = rows
            .into_iter()
            .map(|(coefficients, x, y)| {
                let mut row = vec![0.0; n_vars + 2];
                // `+=` because two of the three nodes may share a group.
                coefficients.into_iter().for_each(|(c, v)| row[c] += v);
                row[n_vars] = x;
                row[n_vars + 1] = y;
                row
            })
            .collect();

        let pivot_of_col = rref(&mut matrix, n_vars);

        // 0 = non-zero would mean the instructions contradict each other.
        if matrix.iter().any(|row| {
            row[..n_vars].iter().all(|v| v.abs() < EPS)
                && (row[n_vars].abs() > 1e-6 || row[n_vars + 1].abs() > 1e-6)
        }) {
            eprintln!("warning: the Between relations are inconsistent");
        }

        // Determined iff it has a pivot and that row is zero in every other (free) column.
        let row = &matrix[pivot_of_col[target_col]?];
        if (0..n_vars).any(|c| c != target_col && row[c].abs() > EPS) {
            return None;
        }

        let to_int = |v: f64| {
            let rounded = v.round();
            debug_assert!((v - rounded).abs() < 1e-6, "non-integer coordinate {v}");
            rounded as isize
        };
        Some((
            to_int(row[n_vars]) + target_delta.0,
            to_int(row[n_vars + 1]) + target_delta.1,
        ))
    }
}
