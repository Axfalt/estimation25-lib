use rand::{Rng, RngExt};
use rayon::prelude::*;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Observation {
    pub round: usize,
    pub min: i64,
    pub max: i64,
}

pub fn parse_obs(s: &str) -> Result<Observation, String> {
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 2 { return Err("Format: PCT:MIN-MAX".into()); }
    let pct: i64 = parts[0].parse().map_err(|_| "Invalid pct")?;
    
    let mut round_match = None;
    for r in 1..=24 {
        let p = ((r as f64 / 24.0) * 100.0).round() as i64;
        if p == pct {
            round_match = Some(r);
            break;
        }
    }
    let round = round_match.ok_or(format!("Invalid percentage {}%", pct))?;
    
    let bounds: Vec<&str> = parts[1].split('-').collect();
    if bounds.len() != 2 { return Err("Format: PCT:MIN-MAX".into()); }
    let min: i64 = bounds[0].parse().map_err(|_| "Invalid min")?;
    let max: i64 = bounds[1].parse().map_err(|_| "Invalid max")?;
    
    Ok(Observation { round, min, max })
}

pub fn deshift(value: i64, bound_min: i64, bound_max: i64, off_min: &mut f64, off_max: &mut f64) -> bool {
    let bound_min_f = (value - bound_min) as f64 / value as f64;
    let bound_max_f = (bound_max - value) as f64 / value as f64;

    if *off_min > bound_min_f {
        *off_max += *off_min - bound_min_f;
        *off_min = bound_min_f;
        true
    } else if *off_max > bound_max_f {
        *off_min += *off_max - bound_max_f;
        *off_max = bound_max_f;
        true
    } else {
        false
    }
}

pub fn simulate_day_params(day: i64) -> (i64, i64, i64, f64, f64) {
    let const_ratio_base = 0.5;
    let const_ratio_low = 0.75;
    let max_ratio = 1.1;

    let ratio_min = if day <= 3 { const_ratio_low } else { max_ratio };
    let ratio_max = if day <= 3 {
        if day <= 1 { const_ratio_base } else { const_ratio_low }
    } else { max_ratio };

    let min = (ratio_min * (f64::max(1.0, (day - 1) as f64) * 0.75 + 2.5).powi(3)).round() as i64;
    let max = (ratio_max * (day as f64 * 0.75 + 3.5).powi(3)).round() as i64;

    let mut rng = rand::rng();

    let mut value = rng.random_range(min..=max);
    if value as f64 > (min as f64 + 0.5 * (max - min) as f64) {
        value = rng.random_range(min..=max);
    }

    let factor = if day <= 15 { 1.0 }
    else if day <= 20 { 0.75 }
    else if day <= 30 { 0.5 }
    else if day <= 40 { 0.25 }
    else { 0.15 };

    let initial_shift = 10.0;
    let offset_min_config = 15.0;
    let offset_max_config = 36.0;
    let variance = 48.0;

    let rand_min = (factor * (offset_min_config - initial_shift) as f64).round() as i64;
    let rand_max = (factor * (offset_max_config - initial_shift) as f64).round() as i64;

    let mut off_min = if rand_min <= rand_max {
        rng.random_range(rand_min..=rand_max) as f64
    } else {
        rand_min as f64
    };
    
    let mut off_max = (factor * (variance - (2.0_f64 * initial_shift))).round() - off_min;

    let max_shift_rand = (initial_shift * factor * 100.0_f64).round() as i64;
    let mut shift_min = if max_shift_rand > 0 {
        rng.random_range(0..=max_shift_rand) as f64 / 10000.0
    } else {
        0.0
    };
    
    let mut shift_max = (factor * initial_shift / 100.0) - shift_min;

    deshift(value, min, max, &mut shift_min, &mut shift_max);

    let target_min = (value as f64 - (value as f64 * shift_min)).round() as i64;
    let target_max = (value as f64 + (value as f64 * shift_max)).round() as i64;

    let mut o1_prc = off_min / 100.0;
    let mut o2_prc = off_max / 100.0;

    let rebound_min = deshift(target_min, min, max, &mut o1_prc, &mut o2_prc);
    let rebound_max = deshift(target_max, min, max, &mut o1_prc, &mut o2_prc);

    if rebound_min || rebound_max {
        off_min = (o1_prc * 100.0).round();
        off_max = (o2_prc * 100.0).round();

        let protect = if day <= 30 { 3.0 } else { 1.0 };

        if off_min < protect {
            off_max -= protect - off_min;
            off_min = protect;
        } else if off_max < protect {
            off_min -= protect - off_max;
            off_max = protect;
        }
    }

    let final_value = value;

    (final_value, target_min, target_max, off_min, off_max)
}

pub fn calculate_offsets(mut offset_min: f64, mut offset_max: f64, min_spread: f64) -> Vec<(f64, f64)> {
    let mut history = Vec::with_capacity(25);
    history.push((offset_min, offset_max)); // Round 0
    
    let end = 24;
    let mut rng = rand::rng();

    for i in 0..end {
        let spendable = (f64::max(0.0, offset_min) + f64::max(0.0, offset_max)) / (24.0 - i as f64);
        
        let min_val = (spendable * 250.0).floor() as i64;
        let max_val = (spendable * 1000.0).floor() as i64;

        if offset_min + offset_max > min_spread {
            let prob_min = offset_min / (offset_min + offset_max);
            let increase_min = rng.random_bool(prob_min);
            
            let alter = if min_val <= max_val {
                rng.random_range(min_val..=max_val) as f64 / 1000.0
            } else { 0.0 };

            if rng.random_bool(0.25) {
                let alter_max = if min_val <= max_val {
                    rng.random_range(min_val..=max_val) as f64 / 1000.0
                } else { 0.0 };
                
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

pub fn is_compatible(
    target_min: i64,
    target_max: i64,
    initial_off_min: f64,
    initial_off_max: f64,
    observations: &[Observation],
) -> bool {
    let min_spread = 0.0;

    for _ in 0..50 {
        let history = calculate_offsets(initial_off_min, initial_off_max, min_spread);
        
        let mut path_valid = true;
        for obs in observations {
            let (off_min, off_max) = history[obs.round];
            let e_min = (target_min as f64 - (target_min as f64 * off_min / 100.0)).round() as i64;
            let e_max = (target_max as f64 + (target_max as f64 * off_max / 100.0)).round() as i64;

            if i64::abs(e_min - obs.min) > 2 || i64::abs(e_max - obs.max) > 20 {
                path_valid = false;
                break;
            }
        }

        if path_valid {
            return true;
        }
    }
    
    false
}

pub fn run_estimator(
    day: i64,
    iterations: usize,
    observations: &[Observation],
) -> (HashMap<i64, usize>, usize) {
    let (distribution, total_matches) = (0..iterations).into_par_iter().fold(
        || (HashMap::new(), 0),
        |mut acc, _| {
            let (value, target_min, target_max, off_min, off_max) = simulate_day_params(day);

            if is_compatible(target_min, target_max, off_min, off_max, observations) {
                *acc.0.entry(value).or_insert(0) += 1;
                acc.1 += 1;
            }

            acc
        }
    ).reduce(
        || (HashMap::new(), 0),
        |mut a, b| {
            for (k, v) in b.0 {
                *a.0.entry(k).or_insert(0) += v;
            }
            (a.0, a.1 + b.1)
        }
    );
    
    (distribution, total_matches)
}
