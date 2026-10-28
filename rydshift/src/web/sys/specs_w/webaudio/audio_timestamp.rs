// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `AudioTimestamp`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AudioTimestamp {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "contextTime"))]
    pub context_time: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "performanceTime"))]
    pub performance_time: Option<f64>,
}

/// The dictionary `AudioSinkOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct AudioSinkOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: AudioSinkType,
}

/// The enumeration `AudioSinkType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AudioSinkType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "none"))]
    None,
}

/// The dictionary `OfflineAudioContextOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct OfflineAudioContextOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "numberOfChannels"))]
    pub number_of_channels: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "length"))]
    pub length: Option<Option<u32>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sampleRate"))]
    pub sample_rate: f32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "renderSizeHint"))]
    pub render_size_hint: Option<AudioContextRenderSizeCategoryOrUnsignedLong>,
}

/// The dictionary `OfflineAudioCompletionEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct OfflineAudioCompletionEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "renderedBuffer"))]
    pub rendered_buffer: AudioBuffer,
}

/// The dictionary `AudioBufferOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct AudioBufferOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "numberOfChannels"))]
    pub number_of_channels: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "length"))]
    pub length: u32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sampleRate"))]
    pub sample_rate: f32,
}

/// The enumeration `ChannelCountMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ChannelCountMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "max"))]
    Max,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "clamped-max"))]
    ClampedMax,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "explicit"))]
    Explicit,
}

/// The enumeration `ChannelInterpretation`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ChannelInterpretation {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "speakers"))]
    Speakers,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "discrete"))]
    Discrete,
}

/// The enumeration `AutomationRate`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AutomationRate {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "a-rate"))]
    ARate,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "k-rate"))]
    KRate,
}

/// The dictionary `AnalyserOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AnalyserOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCountMode"))]
    pub channel_count_mode: Option<ChannelCountMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelInterpretation"))]
    pub channel_interpretation: Option<ChannelInterpretation>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "fftSize"))]
    pub fft_size: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "maxDecibels"))]
    pub max_decibels: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "minDecibels"))]
    pub min_decibels: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "smoothingTimeConstant"))]
    pub smoothing_time_constant: Option<f64>,
}

/// The dictionary `AudioBufferSourceOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AudioBufferSourceOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "buffer"))]
    pub buffer: Option<Option<AudioBuffer>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "detune"))]
    pub detune: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "loop"))]
    pub loop_: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "loopEnd"))]
    pub loop_end: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "loopStart"))]
    pub loop_start: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "playbackRate"))]
    pub playback_rate: Option<f32>,
}

/// The dictionary `AudioProcessingEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct AudioProcessingEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "playbackTime"))]
    pub playback_time: f64,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "inputBuffer"))]
    pub input_buffer: AudioBuffer,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "outputBuffer"))]
    pub output_buffer: AudioBuffer,
}

/// The dictionary `BiquadFilterOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct BiquadFilterOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCountMode"))]
    pub channel_count_mode: Option<ChannelCountMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelInterpretation"))]
    pub channel_interpretation: Option<ChannelInterpretation>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: Option<BiquadFilterType>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "Q"))]
    pub q: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "detune"))]
    pub detune: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "frequency"))]
    pub frequency: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "gain"))]
    pub gain: Option<f32>,
}

/// The enumeration `BiquadFilterType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BiquadFilterType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "lowpass"))]
    Lowpass,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "highpass"))]
    Highpass,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bandpass"))]
    Bandpass,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "lowshelf"))]
    Lowshelf,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "highshelf"))]
    Highshelf,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "peaking"))]
    Peaking,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "notch"))]
    Notch,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "allpass"))]
    Allpass,
}
