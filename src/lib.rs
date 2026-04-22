///Algorithm 1 : In-place greedy approach
/// I clone the array internally to avoid modifying input 

pub fn solve_inplace(arr: &[i64]) -> i64 {
    let mut a = arr.to_vec();
    let mut moves = 0;

    for i in 1..a.len() {
        if a[i] < a[i - 1] {
            moves += a[i - 1] - a[i];
            a[i] = a[i - 1];
        }
    }
    moves
}


//Algorithm 2: Max-tracking greedy approach (no mutation)

pub fn solve_track_max(arr: &[i64]) -> i64 {
    if arr.is_empty() {
        return 0;
    }

    let mut moves = 0;
    let mut max_so_far = arr[0];

    for &x in arr.iter().skip(1) {
        if x < max_so_far {
            moves += max_so_far - x;
        } else {
            max_so_far = x; 
        }
    }

    moves
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_case() {
        let arr = [3, 2, 5, 1, 7];
        assert_eq!(solve_inplace(&arr), 5);
        assert_eq!(solve_track_max(&arr), 5);
    }

    #[test]
    fn test_already_sorted() {
        let arr = vec![1, 2, 3, 4, 5];
        assert_eq!(solve_inplace(&arr), 0);
        assert_eq!(solve_track_max(&arr), 0);
    }

    #[test]
    fn test_reverse_sorted() {
        let arr = vec![5, 4, 3, 2, 1];
        assert_eq!(solve_inplace(&arr), 10);
        assert_eq!(solve_track_max(&arr), 10);
    }

    #[test]
    fn test_single_element() {
        let arr = vec![10];
        assert_eq!(solve_inplace(&arr), 0);
        assert_eq!(solve_track_max(&arr), 0);
    }
}