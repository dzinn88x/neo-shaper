#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shape {
    #[default]
    Sine,
    Triangle,
    RampUp,
    Gate,
}

impl Shape {
    /// Sample a shape at a normalized phase in [0, 1).
    #[inline]
    pub fn sample(self, phase: f32) -> f32 {
        let p = phase.rem_euclid(1.0);
        match self {
            Self::Sine => (std::f32::consts::TAU * p).sin() * 0.5 + 0.5,
            Self::Triangle => 1.0 - (2.0 * p - 1.0).abs(),
            Self::RampUp => p,
            Self::Gate => {
                if p < 0.5 {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_stay_in_unit_range() {
        for shape in [Shape::Sine, Shape::Triangle, Shape::RampUp, Shape::Gate] {
            for step in 0..1000 {
                let y = shape.sample(step as f32 / 1000.0);
                assert!((0.0..=1.0).contains(&y), "{shape:?} produced {y}");
            }
        }
    }
}
