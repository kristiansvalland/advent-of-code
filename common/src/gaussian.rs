use std::{
    borrow::Borrow,
    collections::HashMap,
    hash::Hash,
    ops::{DivAssign, Mul, SubAssign},
};

pub fn gaussian_elimination() {}

/// Linear equation, containing coefficients and a value
///
/// The equation satisfies (Einstein notation):
/// `coefficients_i x_i = V`.
pub struct Equation<K, C, V> {
    pub coefficients: HashMap<K, C>,
    pub pos: V,
}

/// Solve a set of linear equations using gaussian elimination
///
/// ## Algorithm
/// A HashMap is prepared that goes from K -> Equation. At the end of each
/// iteration of the algorithm, the coefficient corresponding to a key `k`
/// will be non-zero only in the equation at `K=k`. Other coefficients might be non-zero too,
/// but only for keys that are not part of the sets keys.
///
/// Each iteration selects a new row from the set of equations. In this case we are looking at the second row to add (l2).
///
/// Step 1:
/// This equation will have its coefficients removed that overlap with the previous seen ones
///                                  [ a b  c | _ ]
/// i.e. first row is            l1: [ 1 1  1 | 1 ] // left most row corresponding to 'a'
/// second is                    l2: [ 1 2  0 | 3 ]
/// then it is reduced to l2->l2-l1: [ 0 1 -1 | 2 ] // after the reduction, this corresponds to 'b'
/// No more reductions can be applied to l2 using the other rows.
///
/// Step 2:
/// The second row is then used to reduce all rows above it:
///                       l1->l1-l2: [ 1 0 2 | -1 ] // corresponds to 'a'
///                              l2: [ 0 1 -1 | 2 ] // corresponds to 'b'
/// Now l2 is inserted into the hashmap at key `b`. The set after the iteration
/// now satisfies the requirement that for any `a`, 'b' in rows.keys(), 'b'!='a', rows['a'].coeff['a'] = 1,
/// rows['a'].coeff['b'] = 0. For 'c' outside rows.keys(), nothing can be said.
pub fn elimination<K, Q, V>(
    equations: impl IntoIterator<Item = Equation<K, f32, V>>,
    at: &Q,
) -> Option<V>
where
    K: Eq + Hash + Clone + Borrow<Q>,
    Q: Eq + Hash + ?Sized,
    V: DivAssign<f32> + Mul<f32, Output = V> + SubAssign + Copy,
{
    let mut rows: HashMap<K, Equation<K, f32, V>> = HashMap::new();
    for mut row in equations {
        // Step 1
        for (leading_coeff_index, other_row) in &rows {
            eliminate(&mut row, other_row, leading_coeff_index);
        }

        // Step 2
        // now all previously seen leading coeff indeces are zerod for `row`
        // look for the first non-zero coefficient which will be this `row`'s own
        // leading coeff index (`current_row_leading_coeff_key`). Then use `current_row_leading_coeff_key` to eliminate
        // the same in all previoously seen rows.
        if let Some((current_row_leading_coeff_key, c1)) = row
            .coefficients
            .iter()
            .find(|(_, v)| v.abs() >= 1e-9) // must be practically non-zero
            .map(|(k, v)| (k.clone(), *v))
        {
            // normalise
            for v in row.coefficients.values_mut() {
                *v /= c1;
            }
            row.pos /= c1;

            // eliminate other rows
            for other_eq in rows.values_mut() {
                eliminate(other_eq, &row, &current_row_leading_coeff_key);
            }

            // finally, insert as the matrix has been fully reduced so far
            rows.insert(current_row_leading_coeff_key.to_owned(), row);
        }
    }

    Some(rows.get(at)?.pos)
}

/// Eliminate coefficient corresponding to `K` from `a` using the equation `b`.
fn eliminate<K, V>(a: &mut Equation<K, f32, V>, b: &Equation<K, f32, V>, key: &K)
where
    K: Eq + Hash + Clone,
    V: Mul<f32, Output = V> + SubAssign + Copy,
{
    if let Some(f) = a.coefficients.get(key).copied().filter(|f| f.abs() >= 1e-9) {
        for (k, v) in &b.coefficients {
            match a.coefficients.get_mut(k) {
                Some(x) => *x -= v * f,
                None => {
                    a.coefficients.insert(k.clone(), -v * f);
                }
            }
        }
        a.pos -= b.pos * f;
        a.coefficients.remove(key);
    }
}
