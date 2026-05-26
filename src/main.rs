use clap::Parser;
use rand::{Rng, RngExt};
use rayon::prelude::*;

#[cfg(test)]
mod tests;

use estimation25::{parse_obs, run_estimator, Observation, simulate_day_params, calculate_offsets};

#[derive(Parser)]
#[command(name = "estimation25")]
struct Args {
    #[arg(short, long)]
    day: i64,

    #[arg(short, long)]
    iterations: usize,

    #[arg(long, value_parser = parse_obs)]
    obs: Vec<Observation>,

    #[arg(long)]
    histogram: bool,
}

fn main() {
    let args = Args::parse();

    println!("Running Watchtower Estimator...");
    println!("Day: {}, Iterations: {}", args.day, args.iterations);

    let obs = if args.obs.is_empty() {
        println!("No observations provided, using hardcoded 100% Day 31 fallback...");
        vec![Observation { round: 24, min: 17188, max: 17674 }]
    } else {
        args.obs
    };

    let start_time = std::time::Instant::now();

    let (distribution, total_matches) = run_estimator(
        args.day,
        args.iterations,
        &obs
    );

    let duration = start_time.elapsed();

    println!("\n=== Results ===");
    println!("Processing time: {:.2?}", duration);
    println!("Total compatible samples: {}", total_matches);

    if args.histogram {
        if total_matches > 0 {
            let mut sorted_keys: Vec<&i64> = distribution.keys().collect();
            sorted_keys.sort();

            for key in sorted_keys {
                let count = distribution.get(key).unwrap();
                let probability = (*count as f64 / total_matches as f64) * 100.0;
                
                // Simple bar chart
                let bar_len = (probability * 2.0).round() as usize;
                let bar = "█".repeat(bar_len);

                println!("{:>5} zombies | {:>5.2}% | {}", key, probability, bar);
            }
        } else {
            println!("No matching samples found. Try increasing iterations or relaxing constraints.");
        }
    } else {
        println!("Pass --histogram to view the probability distribution chart.");
    }
}
