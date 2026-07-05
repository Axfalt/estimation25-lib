use clap::Parser;

#[cfg(test)]
mod tests;

use estimation25::{parse_obs, run_estimator, Observation, TownConfig};

#[derive(Parser)]
#[command(name = "estimation25")]
struct Args {
    #[arg(short, long)]
    day: i64,

    #[arg(short, long)]
    iterations: usize,

    #[arg(long, value_parser = parse_obs)]
    obs: Vec<Observation>,

    /// Output file path for the YAML results.
    #[arg(long, default_value = "results.yaml")]
    output: String,

    /// OptModifierEstimInitialShift — rules.yml: `shift`. Default: 10.
    #[arg(long, default_value_t = 10.0)]
    shift: f64,

    /// OptModifierEstimSpread — rules.yml: `spread`. Default: 10.
    /// min_spread (spending threshold) = spread - shift.
    #[arg(long, default_value_t = 10.0)]
    spread: f64,
}

fn main() {
    let args = Args::parse();

    let config = TownConfig {
        initial_shift: args.shift,
        spread: args.spread,
        ..TownConfig::default()
    };

    println!(
        "Running Watchtower Estimator — Day: {}, Iterations: {}, MinSpread: {}",
        args.day, args.iterations, config.min_spread()
    );

    let obs = if args.obs.is_empty() {
        println!("No observations provided, using hardcoded Round 24 Day 31 fallback...");
        vec![Observation { round: 24, min: 17188, max: 17674 }]
    } else {
        args.obs
    };

    let start_time = std::time::Instant::now();
    let (distribution, total_matches) = run_estimator(args.day, args.iterations, &obs, &config);
    let duration = start_time.elapsed();

    println!("Total compatible samples: {} (in {:.2?})", total_matches, duration);

    // Build YAML output manually
    let mut yaml = String::new();
    yaml.push_str("metadata:\n");
    yaml.push_str(&format!("  day: {}\n", args.day));
    yaml.push_str(&format!("  iterations: {}\n", args.iterations));
    yaml.push_str(&format!("  shift: {}\n", config.initial_shift));
    yaml.push_str(&format!("  spread: {}\n", config.spread));
    yaml.push_str(&format!("  min_spread: {}\n", config.min_spread()));
    yaml.push_str(&format!("  total_matches: {}\n", total_matches));
    yaml.push_str(&format!("  processing_time_ms: {}\n", duration.as_millis()));
    yaml.push_str("\nobservations:\n");
    for obs in &obs {
        yaml.push_str(&format!("  - round: {}\n    min: {}\n    max: {}\n", obs.round, obs.min, obs.max));
    }
    yaml.push_str("\ndistribution:\n");
    for (zombies, count) in &distribution {
        let probability = if total_matches > 0 {
            *count as f64 / total_matches as f64 * 100.0
        } else {
            0.0
        };
        yaml.push_str(&format!("  - zombies: {}\n    count: {}\n    probability: {:.4}\n", zombies, count, probability));
    }

    std::fs::write(&args.output, &yaml)
        .unwrap_or_else(|e| eprintln!("Failed to write {}: {}", args.output, e));

    println!("Results written to {}", args.output);
}
