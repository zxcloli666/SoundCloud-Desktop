pub fn normalize_zero_mean_unit_var(samples: &mut [f32]) {
    if samples.is_empty() {
        return;
    }
    let n = samples.len() as f64;
    let mean = samples.iter().map(|&x| f64::from(x)).sum::<f64>() / n;
    let var = samples
        .iter()
        .map(|&x| {
            let d = f64::from(x) - mean;
            d * d
        })
        .sum::<f64>()
        / n;
    let inv_std = (1.0 / (var.max(0.0) + 1e-5).sqrt()) as f32;
    let mean_f = mean as f32;
    for s in samples {
        *s = (*s - mean_f) * inv_std;
    }
}

pub fn project_frame(
    row: &[f32],
    blank_id: usize,
    unique_tokens: &[usize],
    already_log_probs: bool,
    out: &mut Vec<f32>,
) {
    let lse = if already_log_probs {
        0.0f32
    } else {
        let max_val = row.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let sum: f32 = row.iter().map(|&v| (v - max_val).exp()).sum();
        max_val + sum.ln()
    };
    let blank_lp = row.get(blank_id).copied().unwrap_or(f32::NEG_INFINITY) - lse;
    out.push(blank_lp);
    for &id in unique_tokens {
        let lp = row.get(id).copied().unwrap_or(f32::NEG_INFINITY) - lse;
        out.push(lp);
    }
    let max_non_blank = row
        .iter()
        .enumerate()
        .filter(|&(idx, _)| idx != blank_id)
        .map(|(_, &v)| v)
        .fold(f32::NEG_INFINITY, f32::max)
        - lse;
    out.push(max_non_blank);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_logits_with_log_softmax_accurately() {
        let row = [2.0f32, 0.0, 1.0, 3.0];
        let mut out = Vec::new();
        project_frame(&row, 0, &[2, 3], false, &mut out);
        assert_eq!(out.len(), 4);
        let lse = (2.0f32.exp() + 1.0 + 1.0f32.exp() + 3.0f32.exp()).ln();
        assert!((out[0] - (2.0 - lse)).abs() < 1e-5);
        assert!((out[1] - (1.0 - lse)).abs() < 1e-5);
        assert!((out[2] - (3.0 - lse)).abs() < 1e-5);
        assert!((out[3] - (3.0 - lse)).abs() < 1e-5);
    }

    #[test]
    fn normalizes_waveform_zero_mean_unit_variance() {
        let mut x = vec![1.0, 3.0, 5.0, 7.0];
        normalize_zero_mean_unit_var(&mut x);
        let mean: f32 = x.iter().sum::<f32>() / x.len() as f32;
        let var: f32 = x.iter().map(|&v| v * v).sum::<f32>() / x.len() as f32;
        assert!(mean.abs() < 1e-5);
        assert!((var - 1.0).abs() < 1e-4);
    }
}
