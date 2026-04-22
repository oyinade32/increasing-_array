use criterion::{black_box, criterion_group, criterion_main, Criterion};
use increasing_array::{solve_inplace, solve_track_max};

fn benchmark_algorithms(c: &mut Criterion) {
    // Generate a reasonably large test case
    let data: Vec<i64> = (0..100_000)
        .map(|i| if i % 2 == 0 { i as i64 } else { 1 })
        .collect();

    c.bench_function("inplace_algorithm", |b| {
        b.iter(|| solve_inplace(black_box(&data)))
    });

    c.bench_function("track_max_algorithm", |b| {
        b.iter(|| solve_track_max(black_box(&data)))
    });
}

criterion_group!(benches, benchmark_algorithms);
criterion_main!(benches);