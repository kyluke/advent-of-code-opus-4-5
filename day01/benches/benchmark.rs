use criterion::{black_box, criterion_group, criterion_main, Criterion};
use day01::{parse_input, count_zeros, solve_part1, solve_part1_fast};

fn bench_parse(c: &mut Criterion) {
    let input = include_str!("../input.txt");
    c.bench_function("day01_parse", |b| {
        b.iter(|| parse_input(black_box(input)))
    });
}

fn bench_solve(c: &mut Criterion) {
    let input = include_str!("../input.txt");
    let rotations = parse_input(input);
    c.bench_function("day01_count_zeros", |b| {
        b.iter(|| count_zeros(black_box(&rotations)))
    });
}

fn bench_full(c: &mut Criterion) {
    let input = include_str!("../input.txt");
    c.bench_function("day01_full", |b| {
        b.iter(|| solve_part1(black_box(input)))
    });
}

fn bench_fast(c: &mut Criterion) {
    let input = include_str!("../input.txt");
    c.bench_function("day01_fast", |b| {
        b.iter(|| solve_part1_fast(black_box(input)))
    });
}

criterion_group!(benches, bench_parse, bench_solve, bench_full, bench_fast);
criterion_main!(benches);
