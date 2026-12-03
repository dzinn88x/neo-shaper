use super::AudioModule;

#[derive(Clone, Copy, Debug)]
pub struct Drive {
    pub amount_db: f32,
    pub mix: f32,
    drive_linear: f32,
}

impl Default for Drive {
    fn default() -> Self {
        Self {
            amount_db: 0.0,
            mix: 1.0,
            drive_linear: 1.0,
        }
    }
}

impl Drive {
    /// Recompute block-rate coefficients outside the inner audio loop.
    pub fn prepare(&mut self) {
        self.drive_linear = 10.0_f32
            .powf(self.amount_db.clamp(0.0, 36.0) / 20.0)
            .max(1.0);
    }
}

impl AudioModule for Drive {
    #[inline]
    fn process_sample(&mut self, input: f32, modulation: f32) -> f32 {
        if !input.is_finite() {
            return 0.0;
        }
        let _ = modulation;
        let wet = (input * self.drive_linear).tanh();
        let mix = self.mix.clamp(0.0, 1.0);
        input + (wet - input) * mix
    }

    fn reset(&mut self) {}
    fn name(&self) -> &'static str {
        "Drive"
    }
    fn accent_color(&self) -> [u8; 3] {
        [255, 30, 86]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_mix_is_transparent() {
        let mut drive = Drive {
            amount_db: 24.0,
            mix: 0.0,
            drive_linear: 1.0,
        };
        assert!((drive.process_sample(0.25, 0.0) - 0.25).abs() < 1e-6);
    }

    #[test]
    fn saturation_is_finite_and_bounded() {
        let mut drive = Drive {
            amount_db: 24.0,
            mix: 1.0,
            drive_linear: 10.0_f32.powf(24.0 / 20.0),
        };
        let output = drive.process_sample(100.0, 0.0);
        assert!(output.is_finite());
        assert!(output <= 1.0);
    }
}
