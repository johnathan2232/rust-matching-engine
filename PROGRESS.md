# Development Progress

## Week 1 — Rust Foundations

### Day 1 — Development Environment and Rust Fundamentals

**Status:** Completed, pending final commit.

#### Textbook Reading

- Chapter 1.1 — Installation (PDF pages 9–11)
- Chapter 1.2 — Hello, World! (PDF pages 12–15)
- Chapter 1.3 — Hello, Cargo! (PDF pages 16–20)
- Chapter 1 Summary (PDF page 21)

#### Concepts Learned

- Rust program structure and function syntax
- Unit type
- Macros versus functions
- Source-level syntax
- Compile time versus runtime
- Ahead-of-time compilation
- Compilation and linking
- ELF executables, CPU architectures, and OS compatibility
- Compile-time memory safety versus application correctness
- Cargo commands and build management
- Cargo.toml and Cargo.lock
- Semantic versioning and Rust editions
- Direct and transitive dependencies
- Packages, crates, and modules
- Debug versus release builds
- Basic compiler optimizations

#### Infrastructure Completed

- WSL2 and Ubuntu
- Linux development tools
- Rust and Cargo
- Rustfmt and Clippy
- VS Code WSL integration
- Git and GitHub repository

#### Project Implementation

- Project Task 001: Implemented exchange startup banner.
- Initialized a Cargo binary package.
- Established project documentation and version control.

#### Verification

- Debug build: Passed
- Release build: Passed
- Formatting check: Passed
- Clippy: Passed without warnings
- Manual startup banner execution: Passed
- Automated tests: None implemented yet

#### Technical Decisions

- Develop inside the Linux filesystem using WSL2.
- Use Rust edition 2024 and the stable toolchain.
- Prefer standard library functionality where appropriate.
- Commit Cargo.lock for dependency reproducibility.
- Use optimized builds for future performance benchmarks.
- Prioritize correctness before optimization.

#### Remaining Limitations

- No order representation or order book.
- No matching algorithm.
- No automated tests.
- No networking or concurrency.
- No performance benchmarks.

#### Next Session

Continue with Rust fundamentals and begin applying language concepts to financial order representation according to the learning schedule.