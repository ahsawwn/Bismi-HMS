//! Display-only biometry aids (Hadlock). They print the gestational age each
//! measurement corresponds to and a rough EFW percentile. Nothing here labels a
//! value normal or abnormal: the sonologist's impression is the interpretation.
//! Keep in step with `src/features/gynec/lib/biometry.ts`.

/// Gestational age in weeks for a measurement in mm (Hadlock 1984, cm formulas).
pub fn ga_weeks(kind: &str, mm: f64) -> Option<f64> {
    let cm = mm / 10.0;
    let weeks = match kind {
        "bpd" => 9.54 + 1.482 * cm + 0.1676 * cm * cm,
        "hc" => 8.96 + 0.540 * cm + 0.0003 * cm.powi(3),
        "ac" => 8.14 + 0.753 * cm + 0.0036 * cm * cm,
        "fl" => 10.35 + 2.460 * cm + 0.170 * cm * cm,
        _ => return None,
    };
    (cm > 0.0 && (8.0..=44.0).contains(&weeks)).then_some(weeks)
}

pub fn weeks_label(weeks: f64) -> String {
    let total = (weeks * 7.0).round() as i64;
    format!("{}w {}d", total / 7, total % 7)
}

/// Hadlock 1991 median fetal weight (g) at `weeks`.
fn median_efw(weeks: f64) -> f64 {
    (0.578 + 0.332 * weeks - 0.00354 * weeks * weeks).exp()
}

/// Standard normal CDF (Abramowitz–Stegun 7.1.26).
fn normal_cdf(z: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.3275911 * z.abs() / std::f64::consts::SQRT_2);
    let poly = t * (0.254829592 + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
    let erf = 1.0 - poly * (-(z * z) / 2.0).exp();
    if z >= 0.0 { 0.5 * (1.0 + erf) } else { 0.5 * (1.0 - erf) }
}

/// Rough EFW percentile for a gestation, assuming a 12% SD. 1–99.
pub fn efw_percentile(efw_grams: i64, weeks: i64, days: i64) -> Option<i64> {
    let ga = weeks as f64 + days as f64 / 7.0;
    if !(14.0..=42.0).contains(&ga) || efw_grams <= 0 {
        return None;
    }
    let median = median_efw(ga);
    let z = (efw_grams as f64 - median) / (0.12 * median);
    Some((normal_cdf(z) * 100.0).round().clamp(1.0, 99.0) as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hadlock_ages_agree_for_a_16_week_fetus() {
        for (kind, mm) in [("bpd", 32.0), ("hc", 118.0), ("ac", 105.0), ("fl", 22.0)] {
            let weeks = ga_weeks(kind, mm).unwrap();
            assert!((15.5..17.0).contains(&weeks), "{kind} gave {weeks}");
        }
    }

    #[test]
    fn median_weight_is_the_50th_percentile() {
        let median = median_efw(30.0).round() as i64;
        assert_eq!(efw_percentile(median, 30, 0), Some(50));
        assert_eq!(efw_percentile(165, 10, 0), None);
    }
}
