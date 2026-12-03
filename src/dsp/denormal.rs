/// Replace non-finite and subnormal samples with silence to avoid denormal slow paths.
#[inline]
pub fn sanitize_sample(sample: f32) -> f32 {
    if !sample.is_finite() || sample.abs() < f32::MIN_POSITIVE {
        0.0
    } else {
        sample
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_subnormals_and_non_finite_values() {
        assert_eq!(sanitize_sample(f32::from_bits(1)), 0.0);
        assert_eq!(sanitize_sample(f32::INFINITY), 0.0);
        assert_eq!(sanitize_sample(-0.25), -0.25);
    }
}
