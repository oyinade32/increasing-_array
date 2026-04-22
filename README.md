# Increasing Array Problem — Rust Implementation

##  Overview
This project is a Rust-based solution to the classic "Increasing Array" problem.

Given an array of integers, the goal is to transform it into a non-decreasing sequence by only increasing elements. Each increment operation counts as one move, and the objective is to minimize the total number of moves.

The project is designed as part of a software engineering workflow and includes:
- Two different algorithmic approaches
- Performance benchmarking
- Unit and integration testing
- Clean modular Rust architecture

---

## Problem Statement
You are given an array of `n` integers.

You want to modify it so that:
- Every element is at least as large as the previous one
- Only increment operations (+1) are allowed
- The total number of operations is minimized

---

## Key Idea
Instead of randomly increasing values, we enforce a rule:

Each element must be at least equal to the previous element.

If not, we increase it just enough to satisfy this condition.

---

##  Implemented Algorithms

### 1. In-place Greedy Algorithm
- Iterates through the array
- Modifies elements directly when needed
- Ensures immediate correction of violations
- Simple and intuitive approach

### 2. Max-tracking Greedy Algorithm
- Does NOT modify the original array
- Maintains a running maximum value
- Calculates required increments logically
- More memory-efficient due to no mutation

---

##  Complexity Analysis

Both algorithms have:

- **Time Complexity:** O(n)
- **Space Complexity:**
  - Algorithm 1: O(1) additional space (in-place)
  - Algorithm 2: O(1) additional space (no mutation, only variables)

Although both are linear in theory, they differ in real-world performance due to:
- memory writes
- cache usage
- mutation overhead

---

## Benchmarking
Benchmarking is used to compare the actual runtime performance of both algorithms under identical conditions.

This helps evaluate:
- execution speed differences
- efficiency of memory operations
- real hardware performance beyond Big-O notation

Criterion is used to ensure accurate and statistically stable measurements.

---

## Testing Strategy

The project includes:

### Unit Tests
- Validate correctness of both algorithms
- Check edge cases (sorted arrays, reversed arrays, single element arrays)

###  Integration Tests
- Ensure end-to-end correctness using full input scenarios

Testing ensures reliability and correctness before benchmarking or deployment.

---

## Project Structure

increasing_array/
│
├── Cargo.toml              # Project configuration
├── README.md               # Project documentation
│
├── src/
│   ├── main.rs             # CSES entry point (I/O handling)
│   └── lib.rs              # Core algorithm implementations
│
├── benches/
│   └── benchmark.rs        # Performance comparison of algorithms
│
└── tests/
    └── integration_test.rs # Full system correctness tests

---

##  How to Run the Project

###  Run CSES Solution
cargo run

---

###  Run Tests
cargo test

---

### Run Benchmarks
cargo bench

---

## Technologies Used
- Rust (Systems programming language)
- Criterion (Benchmarking framework)
- Cargo (Build system and package manager)

---

##  Learning Outcome
This project demonstrates:
- Greedy algorithm design
- Algorithm comparison techniques
- Software modularization in Rust
- Benchmarking and performance evaluation
- Testing strategies in real-world systems

---

##  Author
Oyinade Olayinka