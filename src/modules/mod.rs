//! DSP modules used by the fixed, allocation-free processing chain.

pub mod drive;
pub mod volume;

/// Small, sample-oriented module contract. Implementations must not allocate,
/// lock, or perform I/O from `process_sample`.
pub trait AudioModule {
    fn process_sample(&mut self, input: f32, modulation: f32) -> f32;
    fn reset(&mut self);
    fn name(&self) -> &'static str;
    fn accent_color(&self) -> [u8; 3];
}
