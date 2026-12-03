use super::AudioModule;

#[derive(Clone, Copy, Debug)]
pub struct Volume {
    pub gain: f32,
}

impl Default for Volume {
    fn default() -> Self {
        Self { gain: 1.0 }
    }
}

impl AudioModule for Volume {
    #[inline]
    fn process_sample(&mut self, input: f32, modulation: f32) -> f32 {
        let gain = (self.gain * modulation).clamp(0.0, 16.0);
        let output = input * gain;
        if output.is_finite() { output } else { 0.0 }
    }

    fn reset(&mut self) {}
    fn name(&self) -> &'static str {
        "Volume"
    }
    fn accent_color(&self) -> [u8; 3] {
        [0, 255, 136]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unity_gain_preserves_signal() {
        let mut volume = Volume::default();
        assert_eq!(volume.process_sample(-0.5, 1.0), -0.5);
    }
}
