use std::io::{self, Read};

use increasing_array::solve_track_max;

fn main() {
    // Read entire input
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    // First value is n (we don’t actually need it explicitly)
    let _n: usize = iter.next().unwrap().parse().unwrap();

    // Read the array
    let arr: Vec<i64> = iter.map(|x| x.parse().unwrap()).collect();

    let result = solve_track_max(&arr);

    println!("{}", result);
}