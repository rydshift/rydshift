// What `webcodecs-opus-codec-registration` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `OpusEncoderConfig`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct OpusEncoderConfig {
    #[cfg_attr(rydshift, rydshift::host(member = "format"))]
    pub format: Option<OpusBitstreamFormat>,
    #[cfg_attr(rydshift, rydshift::host(member = "signal"))]
    pub signal: Option<OpusSignal>,
    #[cfg_attr(rydshift, rydshift::host(member = "application"))]
    pub application: Option<OpusApplication>,
    #[cfg_attr(rydshift, rydshift::host(member = "frameDuration"))]
    pub frame_duration: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "complexity"))]
    pub complexity: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "packetlossperc"))]
    pub packetlossperc: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "useinbandfec"))]
    pub useinbandfec: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "usedtx"))]
    pub usedtx: Option<bool>,
}

/// The enumeration `OpusBitstreamFormat`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OpusBitstreamFormat {
    #[cfg_attr(rydshift, rydshift::host(value = "opus"))]
    Opus,
    #[cfg_attr(rydshift, rydshift::host(value = "ogg"))]
    Ogg,
}

/// The enumeration `OpusSignal`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OpusSignal {
    #[cfg_attr(rydshift, rydshift::host(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift::host(value = "music"))]
    Music,
    #[cfg_attr(rydshift, rydshift::host(value = "voice"))]
    Voice,
}

/// The enumeration `OpusApplication`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OpusApplication {
    #[cfg_attr(rydshift, rydshift::host(value = "voip"))]
    Voip,
    #[cfg_attr(rydshift, rydshift::host(value = "audio"))]
    Audio,
    #[cfg_attr(rydshift, rydshift::host(value = "lowdelay"))]
    Lowdelay,
}
