use super::shapes::Shape;

#[derive(Clone, Copy, Debug)]
pub struct EnvelopeEngine {
    phase: f64,
    pub rate_hz: f32,
    pub depth: f32,
    pub shape: Shape,
}

impl Default for EnvelopeEngine {
    fn default() -> Self {
        Self {
            phase: 0.0,
            rate_hz: 1.0,
            depth: 1.0,
            shape: Shape::Sine,
        }
    }
}

impl EnvelopeEngine {
    #[inline]
    pub fn next(&mut self, sample_rate: f32) -> f32 {
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return 0.0;
        }
        let value = self.shape.sample(self.phase as f32) * self.depth.clamp(0.0, 1.0);
        self.phase =
            (self.phase + self.rate_hz.clamp(0.01, 40.0) as f64 / sample_rate as f64).fract();
        value
    }

    pub fn reset(&mut self) {
        self.phase = 0.0;
    }
    pub fn phase(&self) -> f32 {
        self.phase as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_advances_at_expected_rate_and_wraps() {
        let mut env = EnvelopeEngine {
            rate_hz: 1.0,
            ..Default::default()
        };
        for _ in 0..48_000 {
            env.next(48_000.0);
        }
        assert!(env.phase() < 1e-4 || (1.0 - env.phase()) < 1e-4);
    }

    #[test]
    fn invalid_sample_rate_does_not_advance() {
        let mut env = EnvelopeEngine::default();
        env.next(0.0);
        assert_eq!(env.phase(), 0.0);
    }
}
