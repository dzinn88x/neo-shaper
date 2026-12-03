pub mod dsp;
pub mod envelope;
pub mod modules;

use modules::{AudioModule, drive::Drive, volume::Volume};
use truce::prelude::*;
use truce_gui_types::layout::{GridLayout, knob, widgets};

#[derive(Params)]
pub struct NeoShaperParams {
    #[param(
        name = "Drive",
        range = "linear(0, 24)",
        unit = "dB",
        smooth = "exp(5)"
    )]
    pub drive: FloatParam,
    #[param(name = "Drive Mix", range = "linear(0, 1)", smooth = "linear(10)")]
    pub drive_mix: FloatParam,
    #[param(
        name = "Output",
        range = "linear(-24, 6)",
        unit = "dB",
        smooth = "exp(5)"
    )]
    pub output: FloatParam,
    #[param(
        name = "LFO Rate",
        range = "linear(0.1, 16)",
        default = 1.0,
        unit = "Hz",
        smooth = "exp(8)"
    )]
    pub lfo_rate: FloatParam,
    #[param(name = "Pump", range = "linear(0, 1)", smooth = "linear(10)")]
    pub pump: FloatParam,
}

use NeoShaperParamsParamId as P;

/// Fixed-size per-instance DSP state; no allocation is required in process().
#[derive(Default)]
pub struct NeoShaper {
    drive: Drive,
    volume: Volume,
    envelope: envelope::engine::EnvelopeEngine,
}

impl PluginLogic for NeoShaper {
    type Params = NeoShaperParams;
    type DspState = Self;

    fn process(
        state: &mut Self::DspState,
        params: &Self::Params,
        buffer: &mut AudioBuffer,
        _events: &EventList,
        context: &mut ProcessContext,
    ) -> ProcessStatus {
        let sample_rate = context.sample_rate as f32;
        state.envelope.rate_hz = params.lfo_rate.read();
        state.drive.amount_db = params.drive.read();
        state.drive.mix = params.drive_mix.read();
        state.drive.prepare();
        state.volume.gain = db_to_linear(params.output.read());

        for sample_idx in 0..buffer.num_samples() {
            let lfo = state.envelope.next(sample_rate);
            let pump = params.pump.read().clamp(0.0, 1.0);
            let gain_mod = 1.0 - lfo * pump;
            for channel in 0..buffer.channels() {
                let (input, output) = buffer.io(channel);
                let driven = state.drive.process_sample(input[sample_idx], 0.0);
                output[sample_idx] = state.volume.process_sample(driven, gain_mod);
            }
        }
        ProcessStatus::Normal
    }

    fn editor(params: Arc<NeoShaperParams>) -> Box<dyn Editor> {
        truce_gui::default_editor(
            params,
            GridLayout::build(vec![widgets(vec![
                knob(P::Drive, "Drive"),
                knob(P::DriveMix, "Mix"),
                knob(P::Output, "Output"),
                knob(P::LfoRate, "LFO Rate"),
                knob(P::Pump, "Pump"),
            ])]),
        )
    }
}

truce::plugin! {
    logic: NeoShaper,
    params: NeoShaperParams,
}

truce::enable_rt_paranoid!();
