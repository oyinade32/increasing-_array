use increasing_array::{solve_inplace, solve_track_max};

#[test]
fn test_sample_case() {
    let arr = vec![3, 2, 5, 1, 7];
    assert_eq!(solve_inplace(&arr), 5);
    assert_eq!(solve_track_max(&arr), 5);
}

#[test]
fn test_large_uniform() {
    let arr = vec![1; 1000];
    assert_eq!(solve_inplace(&arr), 0);
    assert_eq!(solve_track_max(&arr), 0);
}

#[test]
fn test_increasing() {
    let arr = vec![1, 2, 3, 4, 5];
    assert_eq!(solve_inplace(&arr), 0);
    assert_eq!(solve_track_max(&arr), 0);
}

#[test]
fn test_decreasing() {
    let arr = vec![5, 4, 3, 2, 1];
    assert_eq!(solve_inplace(&arr), 10);
    assert_eq!(solve_track_max(&arr), 10);
}