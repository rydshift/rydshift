// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `ChannelMergerOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ChannelMergerOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCountMode"))]
    pub channel_count_mode: Option<ChannelCountMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelInterpretation"))]
    pub channel_interpretation: Option<ChannelInterpretation>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "numberOfInputs"))]
    pub number_of_inputs: Option<u32>,
}

/// The dictionary `ChannelSplitterOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ChannelSplitterOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCountMode"))]
    pub channel_count_mode: Option<ChannelCountMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelInterpretation"))]
    pub channel_interpretation: Option<ChannelInterpretation>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "numberOfOutputs"))]
    pub number_of_outputs: Option<u32>,
}

/// The dictionary `ConstantSourceOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ConstantSourceOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "offset"))]
    pub offset: Option<f32>,
}

/// The dictionary `ConvolverOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ConvolverOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCountMode"))]
    pub channel_count_mode: Option<ChannelCountMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelInterpretation"))]
    pub channel_interpretation: Option<ChannelInterpretation>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "buffer"))]
    pub buffer: Option<Option<AudioBuffer>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "disableNormalization"))]
    pub disable_normalization: Option<bool>,
}

/// The dictionary `DelayOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct DelayOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCountMode"))]
    pub channel_count_mode: Option<ChannelCountMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelInterpretation"))]
    pub channel_interpretation: Option<ChannelInterpretation>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "maxDelayTime"))]
    pub max_delay_time: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "delayTime"))]
    pub delay_time: Option<f64>,
}

/// The dictionary `DynamicsCompressorOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct DynamicsCompressorOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCountMode"))]
    pub channel_count_mode: Option<ChannelCountMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelInterpretation"))]
    pub channel_interpretation: Option<ChannelInterpretation>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "attack"))]
    pub attack: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "knee"))]
    pub knee: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "ratio"))]
    pub ratio: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "release"))]
    pub release: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "threshold"))]
    pub threshold: Option<f32>,
}

/// The dictionary `GainOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GainOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCountMode"))]
    pub channel_count_mode: Option<ChannelCountMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelInterpretation"))]
    pub channel_interpretation: Option<ChannelInterpretation>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "gain"))]
    pub gain: Option<f32>,
}

/// The dictionary `IIRFilterOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct IirFilterOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCountMode"))]
    pub channel_count_mode: Option<ChannelCountMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelInterpretation"))]
    pub channel_interpretation: Option<ChannelInterpretation>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "feedforward"))]
    pub feedforward: Vec<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "feedback"))]
    pub feedback: Vec<f64>,
}

/// The dictionary `MediaElementAudioSourceOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct MediaElementAudioSourceOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mediaElement"))]
    pub media_element: HtmlMediaElement,
}

/// The dictionary `AudioNodeOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AudioNodeOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCountMode"))]
    pub channel_count_mode: Option<ChannelCountMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelInterpretation"))]
    pub channel_interpretation: Option<ChannelInterpretation>,
}

/// The dictionary `MediaStreamAudioSourceOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct MediaStreamAudioSourceOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mediaStream"))]
    pub media_stream: MediaStream,
}

/// The dictionary `MediaStreamTrackAudioSourceOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct MediaStreamTrackAudioSourceOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mediaStreamTrack"))]
    pub media_stream_track: MediaStreamTrack,
}

/// The dictionary `OscillatorOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct OscillatorOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCountMode"))]
    pub channel_count_mode: Option<ChannelCountMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelInterpretation"))]
    pub channel_interpretation: Option<ChannelInterpretation>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: Option<OscillatorType>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "frequency"))]
    pub frequency: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "detune"))]
    pub detune: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "periodicWave"))]
    pub periodic_wave: Option<PeriodicWave>,
}

/// The enumeration `OscillatorType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OscillatorType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sine"))]
    Sine,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "square"))]
    Square,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sawtooth"))]
    Sawtooth,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "triangle"))]
    Triangle,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "custom"))]
    Custom,
}
