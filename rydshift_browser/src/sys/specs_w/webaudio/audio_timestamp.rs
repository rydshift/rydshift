// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `AudioTimestamp`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct AudioTimestamp {
    #[cfg_attr(rydshift, rydshift::host(member = "contextTime"))]
    pub context_time: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "performanceTime"))]
    pub performance_time: Option<f64>,
}

/// The dictionary `AudioSinkOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct AudioSinkOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: AudioSinkType,
}

/// The enumeration `AudioSinkType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AudioSinkType {
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
}

/// The dictionary `OfflineAudioContextOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct OfflineAudioContextOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "numberOfChannels"))]
    pub number_of_channels: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "length"))]
    pub length: Option<Option<u32>>,
    #[cfg_attr(rydshift, rydshift::host(member = "sampleRate"))]
    pub sample_rate: f32,
    #[cfg_attr(rydshift, rydshift::host(member = "renderSizeHint"))]
    pub render_size_hint: Option<AudioContextRenderSizeCategoryOrUnsignedLong>,
}

/// The dictionary `OfflineAudioCompletionEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct OfflineAudioCompletionEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "renderedBuffer"))]
    pub rendered_buffer: AudioBuffer,
}

/// The dictionary `AudioBufferOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct AudioBufferOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "numberOfChannels"))]
    pub number_of_channels: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "length"))]
    pub length: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "sampleRate"))]
    pub sample_rate: f32,
}

/// The enumeration `ChannelCountMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ChannelCountMode {
    #[cfg_attr(rydshift, rydshift::host(value = "max"))]
    Max,
    #[cfg_attr(rydshift, rydshift::host(value = "clamped-max"))]
    ClampedMax,
    #[cfg_attr(rydshift, rydshift::host(value = "explicit"))]
    Explicit,
}

/// The enumeration `ChannelInterpretation`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ChannelInterpretation {
    #[cfg_attr(rydshift, rydshift::host(value = "speakers"))]
    Speakers,
    #[cfg_attr(rydshift, rydshift::host(value = "discrete"))]
    Discrete,
}

/// The enumeration `AutomationRate`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AutomationRate {
    #[cfg_attr(rydshift, rydshift::host(value = "a-rate"))]
    ARate,
    #[cfg_attr(rydshift, rydshift::host(value = "k-rate"))]
    KRate,
}

/// The dictionary `AnalyserOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct AnalyserOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "channelCountMode"))]
    pub channel_count_mode: Option<ChannelCountMode>,
    #[cfg_attr(rydshift, rydshift::host(member = "channelInterpretation"))]
    pub channel_interpretation: Option<ChannelInterpretation>,
    #[cfg_attr(rydshift, rydshift::host(member = "fftSize"))]
    pub fft_size: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "maxDecibels"))]
    pub max_decibels: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "minDecibels"))]
    pub min_decibels: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "smoothingTimeConstant"))]
    pub smoothing_time_constant: Option<f64>,
}

/// The dictionary `AudioBufferSourceOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct AudioBufferSourceOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "buffer"))]
    pub buffer: Option<Option<AudioBuffer>>,
    #[cfg_attr(rydshift, rydshift::host(member = "detune"))]
    pub detune: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "loop"))]
    pub loop_: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "loopEnd"))]
    pub loop_end: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "loopStart"))]
    pub loop_start: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "playbackRate"))]
    pub playback_rate: Option<f32>,
}

/// The dictionary `AudioProcessingEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct AudioProcessingEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "playbackTime"))]
    pub playback_time: f64,
    #[cfg_attr(rydshift, rydshift::host(member = "inputBuffer"))]
    pub input_buffer: AudioBuffer,
    #[cfg_attr(rydshift, rydshift::host(member = "outputBuffer"))]
    pub output_buffer: AudioBuffer,
}

/// The dictionary `BiquadFilterOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct BiquadFilterOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "channelCountMode"))]
    pub channel_count_mode: Option<ChannelCountMode>,
    #[cfg_attr(rydshift, rydshift::host(member = "channelInterpretation"))]
    pub channel_interpretation: Option<ChannelInterpretation>,
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: Option<BiquadFilterType>,
    #[cfg_attr(rydshift, rydshift::host(member = "Q"))]
    pub q: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "detune"))]
    pub detune: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "frequency"))]
    pub frequency: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "gain"))]
    pub gain: Option<f32>,
}

/// The enumeration `BiquadFilterType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BiquadFilterType {
    #[cfg_attr(rydshift, rydshift::host(value = "lowpass"))]
    Lowpass,
    #[cfg_attr(rydshift, rydshift::host(value = "highpass"))]
    Highpass,
    #[cfg_attr(rydshift, rydshift::host(value = "bandpass"))]
    Bandpass,
    #[cfg_attr(rydshift, rydshift::host(value = "lowshelf"))]
    Lowshelf,
    #[cfg_attr(rydshift, rydshift::host(value = "highshelf"))]
    Highshelf,
    #[cfg_attr(rydshift, rydshift::host(value = "peaking"))]
    Peaking,
    #[cfg_attr(rydshift, rydshift::host(value = "notch"))]
    Notch,
    #[cfg_attr(rydshift, rydshift::host(value = "allpass"))]
    Allpass,
}
