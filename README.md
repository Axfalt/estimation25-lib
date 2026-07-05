# MyHordes Attack Estimation Simulator

A high-performance Monte Carlo simulator designed to estimate watchtower bounds and attack parameters for the game MyHordes.

The tool uses multiple threads (via Rayon) to simulate the day's attack generation rules millions of times per second. By feeding it observations from different rounds, the simulator rapidly filters out impossible mathematical paths and computes the probability distribution of the true attack strength.

## Installation

Ensure you have [Rust](https://www.rust-lang.org/) installed. Clone this repository and run a release build (highly recommended for performance):

```bash
cargo build --release
```

## Usage

You can run the estimator via `cargo run --release -- --day <DAY> --iterations <ITERATIONS>`.

### Arguments:
* `--day <DAY>`: **(Required)** The current day of the town to simulate.
* `--iterations <ITERATIONS>`: **(Required)** The number of Monte Carlo iterations to run. Higher numbers yield more precise probability distributions but take longer. A good starting point is `100000` to `1000000`.
* `--obs <ROUND:MIN-MAX>`: **(Optional)** Provide one or more observations to constrain the simulation. Each observation should specify the round number (1 to 24) and the minimum and maximum bounds observed at that round. You can supply multiple `--obs` arguments to dramatically speed up the simulation via early-exits.
* `--histogram`: **(Optional)** If provided, the output will include a probability distribution chart visualised as an ASCII bar chart showing the chance of each specific attack size occurring.

### Examples

**Running a basic simulation for Day 31 with no constraints (uses hardcoded fallback):**
```bash
cargo run --release -- --day 31 --iterations 1000000 --histogram
```

**Providing a single observation at Round 12 (50% mark):**
```bash
cargo run --release -- --day 20 --iterations 500000 --obs "12:14500-15100" --histogram
```

**Providing multiple observations (Highly Recommended):**
Providing multiple constraints allows the engine to instantly prune impossible mathematical paths in early rounds, speeding up the computation drastically.
```bash
cargo run --release -- --day 15 --iterations 1000000 --obs "12:12000-12800" --obs "24:14500-14900" --histogram
```

## Running Tests

To ensure mathematical correctness and test the entropy of the random generation, you can run the test battery:
```bash
cargo test --release
```
*(The `--release` flag is recommended because the entropy test simulates millions of samples.)*
