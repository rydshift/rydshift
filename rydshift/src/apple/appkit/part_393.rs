// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSound {
    /// `AppKit.NSSound.resume()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resume()"))]
    pub fn resume(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSound.stop()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stop()"))]
    pub fn stop(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSound.isPlaying`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPlaying"))]
    pub fn is_playing(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSound.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsSoundDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSound.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsSoundDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSound.duration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSSound.volume`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volume"))]
    pub fn volume(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSound.volume`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volume", set))]
    pub fn set_volume(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSound.currentTime`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentTime"))]
    pub fn current_time(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSound.currentTime`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentTime", set))]
    pub fn set_current_time(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl NsSound {
    /// `AppKit.NSSound.loops`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "loops"))]
    pub fn loops(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSound.loops`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "loops", set))]
    pub fn set_loops(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSound.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsSound> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSSound.init(pasteboardPropertyList:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(pasteboardPropertyList:ofType:)")
    )]
    pub fn with_pasteboard_property_list_of_type(
        platform: Platform,
        property_list: &NsObject,
        type_: &NsPasteboardPasteboardType,
    ) -> Option<NsSound> {
        let _ = (property_list, type_);
        platform.never()
    }

    /// `AppKit.NSSound.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsSound {
        platform.never()
    }

    /// `AppKit.NSSound.readableTypes(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "readableTypes(for:)"))]
    pub fn readable_types(
        platform: Platform,
        pasteboard: &NsPasteboard,
    ) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        platform.never()
    }

    /// `AppKit.NSSound.readingOptions(forType:pasteboard:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "readingOptions(forType:pasteboard:)")
    )]
    pub fn reading_options(
        platform: Platform,
        type_: &NsPasteboardPasteboardType,
        pasteboard: &NsPasteboard,
    ) -> NsPasteboardReadingOptions {
        let _ = (type_, pasteboard);
        platform.never()
    }

    /// `AppKit.NSSound.writableTypes(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "writableTypes(for:)"))]
    pub fn writable_types(&self, pasteboard: &NsPasteboard) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        match self.absent {}
    }

    /// `AppKit.NSSound.writingOptions(forType:pasteboard:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writingOptions(forType:pasteboard:)")
    )]
    pub fn writing_options(
        &self,
        type_: &NsPasteboardPasteboardType,
        pasteboard: &NsPasteboard,
    ) -> NsPasteboardWritingOptions {
        let _ = (type_, pasteboard);
        match self.absent {}
    }

    /// `AppKit.NSSound.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

impl NsSound {
    /// `AppKit.NSSound.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `any AppKit.NSSoundDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSSoundDelegate"))]
pub struct AnyNsSoundDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsSoundDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsSoundDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsSoundDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsSoundDelegate {
    /// An object that conforms to `AppKit.NSSoundDelegate` by `value`'s impl of `NsSoundDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsSoundDelegate>(main: MainThread, value: T) -> AnyNsSoundDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSSoundDelegate`, which a type conforms to through an adapter: `AnyNsSoundDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSSoundDelegate"))]
pub trait NsSoundDelegate: Sized + 'static {
    /// `AppKit.NSSoundDelegate.sound(_:didFinishPlaying:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "sound(_:didFinishPlaying:)")
    )]
    fn sound(&self, main: MainThread, sound: NsSound, flag: bool) {
        let _ = (sound, flag);
        main.never()
    }
}
