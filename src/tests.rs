use super::*;

#[test]
fn test_battery() {
    let test_cases = 10;
    let day = 31;
    let est_iterations = 500000; // Large iterations to guarantee finding the target

    println!("Running test battery with {} cases...", test_cases);
    let mut successes = 0;
    
    for i in 1..=test_cases {
        let (true_value, true_target_min, true_target_max, true_off_min, true_off_max) = simulate_day_params(day);
        
        let history = calculate_offsets(true_off_min, true_off_max, 0.0);
        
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
        
        let (distribution, _) = run_estimator(day, est_iterations, &observations);
        
        if distribution.contains_key(&true_value) {
            successes += 1;
            println!("Test Case {}: SUCCESS (True value {} found in predicted distribution)", i, true_value);
        } else {
            println!("Test Case {}: FAILED (True value {} not found! Bounds were {}-{})", i, true_value, obs_100_min, obs_100_max);
        }
    }
    
    assert_eq!(successes, test_cases, "Test battery failed! Only {}/{} successful.", successes, test_cases);
}
