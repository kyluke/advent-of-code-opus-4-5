# Advent of Code 2024 - Solved with Claude Opus 4.5

Unashamedly solving [Advent of Code](https://adventofcode.com/) puzzles using Claude Opus 4.5.

## Approach

This project embraces AI-assisted development to solve Advent of Code puzzles with a focus on:

- **Test-Driven Development (TDD)**: Every solution starts with tests based on the puzzle examples
- **Domain-Driven Design (DDD)**: Clean, well-modeled solutions that reflect the problem domain
- **Performance Optimization**: Using Rust benchmarks to iterate toward the fastest possible solutions

## Tech Stack

- **Rust** (latest stable)
- **Claude Opus 4.5** - AI pair programmer

## Project Structure

```
advent-of-code-opus-4-5/
├── README.md
├── Cargo.toml
├── day01/
│   ├── src/
│   │   ├── lib.rs
│   │   └── main.rs
│   ├── benches/
│   └── input.txt
├── day02/
│   └── ...
└── day25/
    └── ...
```

## Development Workflow

1. **Read the puzzle** - Understand the problem domain
2. **Write tests** - Start with the provided examples
3. **Implement solution** - Get tests passing with a working solution
4. **Refactor** - Apply DDD principles for clean, readable code
5. **Benchmark** - Measure performance and optimize
6. **Iterate** - Use benchmarks to guide optimizations until satisfied

## Running Solutions

```bash
# Run a specific day's solution
cargo run -p day01

# Run tests for a specific day
cargo test -p day01

# Run benchmarks for a specific day
cargo bench -p day01
```

## Progress

| Day | Part 1 | Part 2 | Benchmarked |
|-----|--------|--------|-------------|
| 01  | ⬜     | ⬜     | ⬜          |
| 02  | ⬜     | ⬜     | ⬜          |
| 03  | ⬜     | ⬜     | ⬜          |
| 04  | ⬜     | ⬜     | ⬜          |
| 05  | ⬜     | ⬜     | ⬜          |
| 06  | ⬜     | ⬜     | ⬜          |
| 07  | ⬜     | ⬜     | ⬜          |
| 08  | ⬜     | ⬜     | ⬜          |
| 09  | ⬜     | ⬜     | ⬜          |
| 10  | ⬜     | ⬜     | ⬜          |
| 11  | ⬜     | ⬜     | ⬜          |
| 12  | ⬜     | ⬜     | ⬜          |
| 13  | ⬜     | ⬜     | ⬜          |
| 14  | ⬜     | ⬜     | ⬜          |
| 15  | ⬜     | ⬜     | ⬜          |
| 16  | ⬜     | ⬜     | ⬜          |
| 17  | ⬜     | ⬜     | ⬜          |
| 18  | ⬜     | ⬜     | ⬜          |
| 19  | ⬜     | ⬜     | ⬜          |
| 20  | ⬜     | ⬜     | ⬜          |
| 21  | ⬜     | ⬜     | ⬜          |
| 22  | ⬜     | ⬜     | ⬜          |
| 23  | ⬜     | ⬜     | ⬜          |
| 24  | ⬜     | ⬜     | ⬜          |
| 25  | ⬜     | ⬜     | ⬜          |

## License

MIT
