/// Longest suffix of `base` (UTF-16 units) equal to a prefix of `delta`,
/// using KMP so the worst case stays linear. Both slices are already bounded
/// by the caller to the maximum overlap.
pub fn suffix_prefix(base: &[u16], delta: &[u16]) -> usize {
    let m = delta.len();
    if m == 0 || base.is_empty() {
        return 0;
    }
    let mut pi = vec![0usize; m];
    let mut j = 0usize;
    for index in 1..m {
        while j > 0 && delta[index] != delta[j] {
            j = pi[j - 1];
        }
        if delta[index] == delta[j] {
            j += 1;
        }
        pi[index] = j;
    }
    let mut q = 0usize;
    for &unit in base {
        if q == m {
            q = pi[m - 1];
        }
        while q > 0 && unit != delta[q] {
            q = pi[q - 1];
        }
        if unit == delta[q] {
            q += 1;
        }
    }
    q
}
