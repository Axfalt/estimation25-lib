use rand::{Rng, RngExt, SeedableRng, rngs::SmallRng};
use rayon::prelude::*;

#[derive(Clone, Debug)]
pub struct Observation {
    pub round: usize,
    pub min: i64,
    pub max: i64,
}

pub fn parse_obs(s: &str) -> Result<Observation, String> {
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 2 { return Err("Format: ROUND:MIN-MAX".into()); }
    let round: usize = parts[0].parse().map_err(|_| "Invalid round")?;
    
    if round == 0 || round > 24 {
        return Err(format!("Round must be between 1 and 24, got {}", round));
    }
    
    let bounds: Vec<&str> = parts[1].split('-').collect();
    if bounds.len() != 2 { return Err("Format: ROUND:MIN-MAX".into()); }
    let min: i64 = bounds[0].parse().map_err(|_| "Invalid min")?;
    let max: i64 = bounds[1].parse().map_err(|_| "Invalid max")?;
    
    Ok(Observation { round, min, max })
}

/// Town configuration mirroring `rules.yml` estimation block.
/// Defaults match the standard MyHordes town configuration.
#[derive(Clone, Debug)]
pub struct TownConfig {
    /// `OptModifierEstimInitialShift` — rules.yml: `shift: 10`
    pub initial_shift: f64,
    /// `OptModifierEstimSpread` — rules.yml: `spread: 10`
    pub spread: f64,
    /// `OptModifierEstimVariance` — rules.yml: `variance: 48`
    pub variance: f64,
    /// `OptModifierEstimOffsetMin` — rules.yml: `offset.min: 15`
    pub offset_min: f64,
    /// `OptModifierEstimOffsetMax` — rules.yml: `offset.max: 36`
    pub offset_max: f64,
}

impl Default for TownConfig {
    fn default() -> Self {
        Self {
            initial_shift: 10.0,
            spread: 10.0,
            variance: 48.0,
            offset_min: 15.0,
            offset_max: 36.0,
        }
    }
}

impl TownConfig {
    /// PHP: `min_spread = OptModifierEstimSpread - OptModifierEstimInitialShift`
    pub fn min_spread(&self) -> f64 {
        self.spread - self.initial_shift
    }
}

/// Clamps off_min/off_max (as ratios, not percentages) so they don't push the display range
/// outside [bound_min, bound_max]. Transfers any excess from one side to the other.
/// Mirrors PHP's PrepareZombieAttackEstimationAction::deshift().
pub fn deshift(value: i64, bound_min: i64, bound_max: i64, off_min: &mut f64, off_max: &mut f64) -> bool {
    let bmin = (value - bound_min) as f64 / value as f64;
    let bmax = (bound_max - value) as f64 / value as f64;

    if *off_min > bmin {
        *off_max += *off_min - bmin;
        *off_min = bmin;
        true
    } else if *off_max > bmax {
        *off_min += *off_max - bmax;
        *off_max = bmax;
        true
    } else {
        false
    }
}

pub fn simulate_day_params(
    day: i64, 
    rng: &mut impl Rng,
    obs_min_bound: Option<i64>,
    obs_max_bound: Option<i64>,
    config: &TownConfig,
    off_min_override: Option<(f64, f64)>,
) -> (i64, i64, i64, f64, f64) {
    let const_ratio_base = 0.5;
    let const_ratio_low = 0.75;
    let max_ratio = 1.1;

    let ratio_min = if day <= 3 { const_ratio_low } else { max_ratio };
    let ratio_max = if day <= 3 {
        if day <= 1 { const_ratio_base } else { const_ratio_low }
    } else { max_ratio };

    let theoretical_min = (ratio_min * (f64::max(1.0, (day - 1) as f64) * 0.75 + 2.5).powi(3)).round() as i64;
    let theoretical_max = (ratio_max * (day as f64 * 0.75 + 3.5).powi(3)).round() as i64;

    let mut gen_min = theoretical_min;
    let mut gen_max = theoretical_max;

    if let Some(obs_min) = obs_min_bound {
        gen_min = i64::max(gen_min, obs_min);
    }
    if let Some(obs_max) = obs_max_bound {
        gen_max = i64::min(gen_max, obs_max);
    }

    if gen_min > gen_max {
        gen_max = gen_min;
    }

    let mut value = rng.random_range(gen_min..=gen_max);
    // PHP re-rolls (unconditionally takes second draw) if first draw is above the theoretical midpoint.
    if value as f64 > (theoretical_min as f64 + 0.5 * (theoretical_max - theoretical_min) as f64) {
        value = rng.random_range(gen_min..=gen_max);
    }

    let factor = if day <= 15 { 1.0 }
    else if day <= 20 { 0.75 }
    else if day <= 30 { 0.5 }
    else if day <= 40 { 0.25 }
    else { 0.15 };

    // PHP: off_min = mt_rand(round(factor*(offsetMin-shift)), round(factor*(offsetMax-shift)))
    //      off_max = round(factor*(variance - 2*shift)) - off_min
    let rand_min = (factor * (config.offset_min - config.initial_shift)).round() as i64;
    let rand_max = (factor * (config.offset_max - config.initial_shift)).round() as i64;

    let mut off_min = if let Some((lo, hi)) = off_min_override {
        let lo_i = (lo.round() as i64).clamp(rand_min, rand_max);
        let hi_i = (hi.round() as i64).clamp(rand_min, rand_max);
        if lo_i >= hi_i { lo_i as f64 } else { rng.random_range(lo_i..=hi_i) as f64 }
    } else if rand_min <= rand_max {
        rng.random_range(rand_min..=rand_max) as f64
    } else {
        rand_min as f64
    };

    let mut off_max = (factor * (config.variance - 2.0 * config.initial_shift)).round() - off_min;

    // PHP: shift_min = mt_rand(0, initialShift * factor * 100) / 10000
    //      shift_max = factor * initialShift / 100 - shift_min
    // These define the initial display window: [value*(1-shift_min), value*(1+shift_max)]
    let shift_range = (config.initial_shift * factor * 100.0) as i64;
    let mut shift_min = if shift_range > 0 {
        rng.random_range(0..=shift_range) as f64 / 10000.0
    } else {
        0.0
    };
    let mut shift_max = (factor * config.initial_shift / 100.0) - shift_min;

    // Rebase shifts to stay within theoretical bounds
    deshift(value, theoretical_min, theoretical_max, &mut shift_min, &mut shift_max);

    let target_min = (value as f64 - value as f64 * shift_min).round() as i64;
    let target_max = (value as f64 + value as f64 * shift_max).round() as i64;

    // Check if offsets (as ratios) would push the display range outside [theoretical_min, theoretical_max].
    let mut o1_prc = off_min / 100.0;
    let mut o2_prc = off_max / 100.0;

    let rebound_min = deshift(target_min, theoretical_min, theoretical_max, &mut o1_prc, &mut o2_prc);
    let rebound_max = deshift(target_max, theoretical_min, theoretical_max, &mut o1_prc, &mut o2_prc);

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

    // PHP stores floor() of off_min/off_max (via setOffsetMin(floor($off_min)))
    off_min = off_min.floor();
    off_max = off_max.floor();

    (value, target_min, target_max, off_min, off_max)
}

#[derive(Clone, Debug)]
pub struct Particle {
    pub value: i64,
    pub target_min: i64,
    pub target_max: i64,
    pub off_min: f64,
    pub off_max: f64,
}

/// Advances one spending step.
/// `min_spread` = `TownConfig::min_spread()` = `spread - initial_shift`.
pub fn advance_particle(p: &mut Particle, round: i64, min_spread: f64, rng: &mut impl Rng) {
    if p.off_min + p.off_max > min_spread {
        let prob = if p.off_min + p.off_max > 0.0 {
            p.off_min / (p.off_min + p.off_max)
        } else {
            0.0
        };
        let increase_min = rng.random_bool(prob);
        let spendable = (f64::max(0.0, p.off_min) + f64::max(0.0, p.off_max)) / (24.0 - round as f64);
        
        let min_val = (spendable * 250.0).floor() as i64;
        let max_val = (spendable * 1000.0).floor() as i64;
        
        let alter = if min_val <= max_val {
            rng.random_range(min_val..=max_val) as f64 / 1000.0
        } else { 0.0 };

        if rng.random_ratio(25, 100) {
            let alter_max = if min_val <= max_val {
                rng.random_range(min_val..=max_val) as f64 / 1000.0
            } else { 0.0 };
            p.off_min = f64::max(0.0, p.off_min - alter);
            p.off_max = f64::max(0.0, p.off_max - alter_max);
        } else {
            if increase_min && p.off_min > 0.0 {
                p.off_min = f64::max(0.0, p.off_min - alter);
            } else {
                p.off_max = f64::max(0.0, p.off_max - alter);
            }
        }
    }
}

pub fn run_estimator(
    day: i64,
    iterations: usize,
    observations: &[Observation],
    config: &TownConfig,
) -> (std::collections::BTreeMap<i64, usize>, usize) {
    let obs_min_bound = observations.iter().map(|o| o.min).max();
    let obs_max_bound = observations.iter().map(|o| o.max).min();
    let min_spread = config.min_spread();

    let blocks = i64::max(1, (day as f64 / 5.0).ceil() as i64 * 5);

    let factor = if day <= 15 { 1.0 }
    else if day <= 20 { 0.75 }
    else if day <= 30 { 0.5 }
    else if day <= 40 { 0.25 }
    else { 0.15 };

    let total_offset = (factor * (config.variance - 2.0 * config.initial_shift)).round();
    let rand_min_f = (factor * (config.offset_min - config.initial_shift)).round();
    let rand_max_f = (factor * (config.offset_max - config.initial_shift)).round();

    let first_obs = observations.iter().min_by_key(|o| o.round);
    let last_obs  = observations.iter().max_by_key(|o| o.round);

    // Each scenario: (off_min_lo, off_min_hi, weight).
    //
    // Routing by first_obs.round:
    //   round == 1 → exactly 1 spending step between rounds 0 and 1.
    //                3-scenario inference: A (only min spent), B (only max spent), C (both).
    //   round >  1 → too many stochastic steps to invert; fall back to prior-based.
    //   no distinct obs → prior-based (low/mid/high of [rand_min, rand_max]).
    let scenarios: Vec<(f64, f64, f64)> = match (first_obs, last_obs) {
        (Some(f_obs), Some(l_obs)) if f_obs.round != l_obs.round => {
            let tm = l_obs.min as f64;  // ≈ target_min  (offsets ≈ 0 at last round)
            let tx = l_obs.max as f64;  // ≈ target_max

            if f_obs.round == 1 {
                // 3-scenario: exactly 1 spending step from round 0 to round 1.
                let off_min_1 = if tm > 0.0 { ((tm - f_obs.min as f64) / tm * 100.0).max(0.0) } else { 0.0 };
                let off_max_1 = if tx > 0.0 { ((f_obs.max as f64 - tx) / tx * 100.0).max(0.0) } else { 0.0 };
                let total_1 = off_min_1 + off_max_1;

                let off_min_a = (total_offset - off_max_1).clamp(rand_min_f, rand_max_f);
                let off_min_b = off_min_1.clamp(rand_min_f, rand_max_f);
                let (off_min_c_lo, off_min_c_hi) = (off_min_b.min(off_min_a), off_min_b.max(off_min_a));

                let prob_a = if total_1 > 0.0 { 0.75 * off_min_1 / total_1 } else { 0.375 };
                let prob_b = if total_1 > 0.0 { 0.75 * off_max_1 / total_1 } else { 0.375 };

                vec![
                    (off_min_a, off_min_a, prob_a),
                    (off_min_b, off_min_b, prob_b),
                    (off_min_c_lo, off_min_c_hi, 0.25),
                ]

            } else {
                // round > 1: inversion not tractable; fall back to prior-based sampling.
                let mid = ((rand_min_f + rand_max_f) / 2.0).round();
                vec![
                    (rand_min_f, rand_min_f, 1.0 / 3.0),
                    (mid,        mid,        1.0 / 3.0),
                    (rand_max_f, rand_max_f, 1.0 / 3.0),
                ]
            }
        }
        _ => {
            let mid = ((rand_min_f + rand_max_f) / 2.0).round();
            vec![
                (rand_min_f, rand_min_f, 1.0 / 3.0),
                (mid,        mid,        1.0 / 3.0),
                (rand_max_f, rand_max_f, 1.0 / 3.0),
            ]
        }
    };

    let total_weight: f64 = scenarios.iter().map(|(_, _, w)| *w).sum();
    let target_round = last_obs.map(|o| o.round).unwrap_or(0);

    let mut combined: std::collections::BTreeMap<i64, usize> = std::collections::BTreeMap::new();
    let mut total_matches = 0;

    for (off_min_lo, off_min_hi, weight) in &scenarios {
        let n = ((weight / total_weight) * iterations as f64).round() as usize;
        if n == 0 { continue; }

        let override_val = Some((*off_min_lo, *off_min_hi));

        let mut particles: Vec<Particle> = (0..n)
            .into_par_iter()
            .map_init(
                || SmallRng::from_rng(&mut rand::rng()),
                |rng, _| {
                    let (value, target_min, target_max, off_min, off_max) =
                        simulate_day_params(day, rng, obs_min_bound, obs_max_bound, config, override_val);
                    Particle { value, target_min, target_max, off_min, off_max }
                }
            )
            .collect();

        for step in 1..=target_round {
            particles.par_iter_mut().for_each_init(
                || SmallRng::from_rng(&mut rand::rng()),
                |rng, p| advance_particle(p, (step - 1) as i64, min_spread, rng)
            );
        }

        // Filter only on last obs: offsets ≈ 0 there, so this check is path-independent.
        if let Some(obs) = last_obs {
            let obs_min_block = (obs.min as f64 / blocks as f64).floor() as i64 * blocks;
            let obs_max_block = (obs.max as f64 / blocks as f64).ceil() as i64 * blocks;
            particles.retain(|p| {
                let e_min = (p.target_min as f64 - (p.target_min as f64 * p.off_min / 100.0)).round() as i64;
                let e_max = (p.target_max as f64 + (p.target_max as f64 * p.off_max / 100.0)).round() as i64;
                let e_min_block = (e_min as f64 / blocks as f64).floor() as i64 * blocks;
                let e_max_block = (e_max as f64 / blocks as f64).ceil() as i64 * blocks;
                e_min_block == obs_min_block && e_max_block == obs_max_block
            });
        }

        total_matches += particles.len();
        for p in particles {
            *combined.entry(p.value).or_insert(0) += 1;
        }
    }

    (combined, total_matches)
}
