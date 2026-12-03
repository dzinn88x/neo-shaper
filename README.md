# NEO Shaper

NEO Shaper is an experimental modular audio effect plugin written in Rust with the `truce` framework. It targets CLAP and VST3.

## Current implementation

The first milestone contains a real-time-safe, fixed-size DSP chain with a soft-saturation Drive module, output gain, and a reusable periodic envelope/LFO with sine, triangle, ramp, and gate shapes. The initial editor uses the supported truce built-in renderer and exposes the first controls. The requested full Vizia interface and Vulkan rendering are not enabled yet: the current truce 7.x crates.io release does not publish a Vizia adapter, while public documentation found for `truce_vizia` identifies a 6.x backend and a GL-based stack. This will be revisited when a matching published integration can be verified.

The plugin does not yet implement the full 13-module feature set, 3-band crossover, dynamic module management, or complete preset browser. Those are planned as incremental milestones rather than being represented as finished features.

## Build and test

Install Rust stable and the Linux ALSA development package (`libasound2-dev` on Debian/Ubuntu) for the standalone runner.

```sh
cargo test --lib --no-default-features
cargo check --all-targets
cargo truce build --clap --vst3
```

The generated VST3 and CLAP bundles are placed under `target/bundles/` by `cargo truce build`.

## CPU targets

The official truce builder targets `x86-64-v3` (including AVX2/FMA) by default for x86_64 builds, which covers Intel Haswell. ARM builds keep their native NEON target. The audio callback is designed to avoid allocation and locks.

## Repository status

The public repository is [dzinn88x/neo-shaper](https://github.com/dzinn88x/neo-shaper). The initial implementation and a Linux x86_64 CLAP/VST3 GitHub Actions build are published on the `main` branch. This is an early milestone; see the limitations above for features still to be implemented.
