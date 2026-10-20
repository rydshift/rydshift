// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `PannerOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct PannerOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "channelCountMode"))]
    pub channel_count_mode: Option<ChannelCountMode>,
    #[cfg_attr(rydshift, rydshift::host(member = "channelInterpretation"))]
    pub channel_interpretation: Option<ChannelInterpretation>,
    #[cfg_attr(rydshift, rydshift::host(member = "panningModel"))]
    pub panning_model: Option<PanningModelType>,
    #[cfg_attr(rydshift, rydshift::host(member = "distanceModel"))]
    pub distance_model: Option<DistanceModelType>,
    #[cfg_attr(rydshift, rydshift::host(member = "positionX"))]
    pub position_x: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "positionY"))]
    pub position_y: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "positionZ"))]
    pub position_z: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "orientationX"))]
    pub orientation_x: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "orientationY"))]
    pub orientation_y: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "orientationZ"))]
    pub orientation_z: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "refDistance"))]
    pub ref_distance: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "maxDistance"))]
    pub max_distance: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "rolloffFactor"))]
    pub rolloff_factor: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "coneInnerAngle"))]
    pub cone_inner_angle: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "coneOuterAngle"))]
    pub cone_outer_angle: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "coneOuterGain"))]
    pub cone_outer_gain: Option<f64>,
}

/// The enumeration `PanningModelType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PanningModelType {
    #[cfg_attr(rydshift, rydshift::host(value = "equalpower"))]
    Equalpower,
    #[cfg_attr(rydshift, rydshift::host(value = "HRTF"))]
    Hrtf,
}

/// The enumeration `DistanceModelType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DistanceModelType {
    #[cfg_attr(rydshift, rydshift::host(value = "linear"))]
    Linear,
    #[cfg_attr(rydshift, rydshift::host(value = "inverse"))]
    Inverse,
    #[cfg_attr(rydshift, rydshift::host(value = "exponential"))]
    Exponential,
}

/// The dictionary `PeriodicWaveOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct PeriodicWaveOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "disableNormalization"))]
    pub disable_normalization: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "real"))]
    pub real: Option<Vec<f32>>,
    #[cfg_attr(rydshift, rydshift::host(member = "imag"))]
    pub imag: Option<Vec<f32>>,
}

/// The dictionary `StereoPannerOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct StereoPannerOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "channelCountMode"))]
    pub channel_count_mode: Option<ChannelCountMode>,
    #[cfg_attr(rydshift, rydshift::host(member = "channelInterpretation"))]
    pub channel_interpretation: Option<ChannelInterpretation>,
    #[cfg_attr(rydshift, rydshift::host(member = "pan"))]
    pub pan: Option<f32>,
}

/// The dictionary `WaveShaperOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct WaveShaperOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "channelCountMode"))]
    pub channel_count_mode: Option<ChannelCountMode>,
    #[cfg_attr(rydshift, rydshift::host(member = "channelInterpretation"))]
    pub channel_interpretation: Option<ChannelInterpretation>,
    #[cfg_attr(rydshift, rydshift::host(member = "curve"))]
    pub curve: Option<Vec<f32>>,
    #[cfg_attr(rydshift, rydshift::host(member = "oversample"))]
    pub oversample: Option<OverSampleType>,
}

/// The enumeration `OverSampleType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OverSampleType {
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::host(value = "2x"))]
    Value2X,
    #[cfg_attr(rydshift, rydshift::host(value = "4x"))]
    Value4X,
}

/// The dictionary `AudioWorkletNodeOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct AudioWorkletNodeOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "channelCountMode"))]
    pub channel_count_mode: Option<ChannelCountMode>,
    #[cfg_attr(rydshift, rydshift::host(member = "channelInterpretation"))]
    pub channel_interpretation: Option<ChannelInterpretation>,
    #[cfg_attr(rydshift, rydshift::host(member = "numberOfInputs"))]
    pub number_of_inputs: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "numberOfOutputs"))]
    pub number_of_outputs: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "outputChannelCount"))]
    pub output_channel_count: Option<Vec<u32>>,
    #[cfg_attr(rydshift, rydshift::host(member = "parameterData"))]
    pub parameter_data: Option<Vec<(String, f64)>>,
    #[cfg_attr(rydshift, rydshift::host(member = "processorOptions"))]
    pub processor_options: Option<JsValue>,
}

/// The enumeration `AudioContextLatencyCategory`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AudioContextLatencyCategory {
    #[cfg_attr(rydshift, rydshift::host(value = "balanced"))]
    Balanced,
    #[cfg_attr(rydshift, rydshift::host(value = "interactive"))]
    Interactive,
    #[cfg_attr(rydshift, rydshift::host(value = "playback"))]
    Playback,
}

/// The enumeration `AudioContextRenderSizeCategory`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AudioContextRenderSizeCategory {
    #[cfg_attr(rydshift, rydshift::host(value = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift::host(value = "hardware"))]
    Hardware,
}
