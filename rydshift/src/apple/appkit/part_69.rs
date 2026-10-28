// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsBitmapImageRepPropertyKey {
    /// `AppKit.NSBitmapImageRep.PropertyKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsBitmapImageRepPropertyKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.PropertyKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsBitmapImageRepPropertyKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.PropertyKey.compressionMethod`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "compressionMethod"))]
    pub fn compression_method(platform: Platform) -> NsBitmapImageRepPropertyKey {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.PropertyKey.compressionFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "compressionFactor"))]
    pub fn compression_factor(platform: Platform) -> NsBitmapImageRepPropertyKey {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.PropertyKey.ditherTransparency`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ditherTransparency"))]
    pub fn dither_transparency(platform: Platform) -> NsBitmapImageRepPropertyKey {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.PropertyKey.rgbColorTable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rgbColorTable"))]
    pub fn rgb_color_table(platform: Platform) -> NsBitmapImageRepPropertyKey {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.PropertyKey.interlaced`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "interlaced"))]
    pub fn interlaced(platform: Platform) -> NsBitmapImageRepPropertyKey {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.PropertyKey.colorSyncProfileData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "colorSyncProfileData")
    )]
    pub fn color_sync_profile_data(platform: Platform) -> NsBitmapImageRepPropertyKey {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.PropertyKey.frameCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "frameCount"))]
    pub fn frame_count(platform: Platform) -> NsBitmapImageRepPropertyKey {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.PropertyKey.currentFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "currentFrame"))]
    pub fn current_frame(platform: Platform) -> NsBitmapImageRepPropertyKey {
        platform.never()
    }
}

impl NsBitmapImageRepPropertyKey {
    /// `AppKit.NSBitmapImageRep.PropertyKey.currentFrameDuration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "currentFrameDuration")
    )]
    pub fn current_frame_duration(platform: Platform) -> NsBitmapImageRepPropertyKey {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.PropertyKey.loopCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "loopCount"))]
    pub fn loop_count(platform: Platform) -> NsBitmapImageRepPropertyKey {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.PropertyKey.gamma`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gamma"))]
    pub fn gamma(platform: Platform) -> NsBitmapImageRepPropertyKey {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.PropertyKey.progressive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "progressive"))]
    pub fn progressive(platform: Platform) -> NsBitmapImageRepPropertyKey {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.PropertyKey.exifData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "exifData"))]
    pub fn exif_data(platform: Platform) -> NsBitmapImageRepPropertyKey {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.PropertyKey.imageIPTCData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "imageIPTCData"))]
    pub fn image_iptc_data(platform: Platform) -> NsBitmapImageRepPropertyKey {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.PropertyKey.fallbackBackgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fallbackBackgroundColor")
    )]
    pub fn fallback_background_color(platform: Platform) -> NsBitmapImageRepPropertyKey {
        platform.never()
    }
}

/// `AppKit.NSBitmapImageRep.TIFFCompression`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSBitmapImageRep.TIFFCompression")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsBitmapImageRepTiffCompression {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ccittfax3"))]
    Ccittfax3,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ccittfax4"))]
    Ccittfax4,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lzw"))]
    Lzw,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "jpeg"))]
    Jpeg,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "next"))]
    Next,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "packBits"))]
    PackBits,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "oldJPEG"))]
    OldJpeg,
}

/// `AppKit.NSBorderType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSBorderType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsBorderType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "noBorder"))]
    NoBorder,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lineBorder"))]
    LineBorder,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bezelBorder"))]
    BezelBorder,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "grooveBorder"))]
    GrooveBorder,
}

/// `AppKit.NSBox`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSBox", main_actor))]
pub struct NsBox {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsBox {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsBox {
    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSBox`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsBox> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsBox) -> bool {
        let _ = other;
        match self.absent {}
    }
}
