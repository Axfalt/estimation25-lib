use super::*;
use rand::RngExt;

fn calculate_offsets(mut offset_min: f64, mut offset_max: f64, min_spread: f64, rng: &mut impl rand::Rng) -> Vec<(f64, f64)> {
    let mut history = Vec::with_capacity(25);
    history.push((offset_min, offset_max));
    
    let end = 24;
    for i in 0..end {
        let spendable = (f64::max(0.0, offset_min) + f64::max(0.0, offset_max)) / (24.0 - i as f64);
        let min_val = (spendable * 250.0).floor() as i64;
        let max_val = (spendable * 1000.0).floor() as i64;

        if offset_min + offset_max > min_spread {
            let prob_min = offset_min / (offset_min + offset_max);
            let increase_min = rng.random_bool(prob_min);
            let alter = if min_val <= max_val { rng.random_range(min_val..=max_val) as f64 / 1000.0 } else { 0.0 };
            
            if rng.random_bool(0.25) {
                let alter_max = if min_val <= max_val { rng.random_range(min_val..=max_val) as f64 / 1000.0 } else { 0.0 };
                offset_min = f64::max(0.0, offset_min - alter);
                offset_max = f64::max(0.0, offset_max - alter_max);
            } else {
                if increase_min && offset_min > 0.0 {
                    offset_min = f64::max(0.0, offset_min - alter);
                } else {
                    offset_max = f64::max(0.0, offset_max - alter);
                }
            }
        }
        history.push((offset_min, offset_max));
    }
    history
}

#[test]
fn test_battery() {
    let test_cases = 10;
    let day = 2;
    let est_iterations = 100000;
    let mut rng = rand::rng();
    let config = estimation25::TownConfig::default();

    println!("Running test battery with {} cases (shift={}, spread={}, min_spread={})...",
             test_cases, config.initial_shift, config.spread, config.min_spread());
    let mut successes = 0;
    
    for i in 1..=test_cases {
        let (true_value, true_target_min, true_target_max, true_off_min, true_off_max) =
            estimation25::simulate_day_params(day, &mut rng, None, None, &config, None);
        
        let history = calculate_offsets(true_off_min, true_off_max, config.min_spread(), &mut rng);
        
        // Take a 50% observation
        let (mid_off_min, mid_off_max) = history[12];
        let obs_50_min = (true_target_min as f64 - (true_target_min as f64 * mid_off_min / 100.0)).round() as i64;
        let obs_50_max = (true_target_max as f64 + (true_target_max as f64 * mid_off_max / 100.0)).round() as i64;
        
        // Take a 100% observation
        let (final_off_min, final_off_max) = history[24];
        let obs_100_min = (true_target_min as f64 - (true_target_min as f64 * final_off_min / 100.0)).round() as i64;
        let obs_100_max = (true_target_max as f64 + (true_target_max as f64 * final_off_max / 100.0)).round() as i64;
        
        let observations = vec![
            Observation { round: 12, min: obs_50_min, max: obs_50_max },
            Observation { round: 24, min: obs_100_min, max: obs_100_max },
        ];
        
        let (distribution, _) = estimation25::run_estimator(day, est_iterations, &observations, &config);
        
        if distribution.contains_key(&true_value) {
            successes += 1;
            println!("Test Case {}: SUCCESS (True value {} found in predicted distribution)", i, true_value);
        } else {
            println!("Test Case {}: FAILED (True value {} not found! target={}-{} off={}/{})",
                     i, true_value, true_target_min, true_target_max, true_off_min, true_off_max);
        }
    }
    
    assert_eq!(successes, test_cases, "Test battery failed! Only {}/{} successful.", successes, test_cases);
}

#[test]
fn test_entropy() {
    use std::collections::HashSet;
    let mut rng = rand::rng();
    let config = estimation25::TownConfig::default();
    
    println!("Checking simulation parameter entropy (shift={}, spread={})...",
             config.initial_shift, config.spread);
    for day in [1, 2, 5, 10, 15, 20] {
        let mut set = HashSet::new();
        for _ in 0..500_000 {
            let params = estimation25::simulate_day_params(day, &mut rng, None, None, &config, None);
            let key = (params.0, params.1, params.2, params.3.to_bits(), params.4.to_bits());
            set.insert(key);
        }
        println!("Unique params in 500k for day {}: {}", day, set.len());
        
        let expected_min = if day <= 1 { 10 } else if day <= 2 { 500 } else { 1_000 };
        assert!(set.len() > expected_min, "Entropy collapsed for day {}! Only {} unique paths found.", day, set.len());
    }
}
