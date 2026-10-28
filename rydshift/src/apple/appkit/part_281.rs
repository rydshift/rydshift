// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSound {
    /// `AppKit.NSSound.beep()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "beep()"))]
    pub fn beep(platform: Platform) {
        platform.never()
    }

    /// `AppKit.NSSound.init(contentsOf:byReference:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOf:byReference:)"))]
    pub fn with_contents_of_by_reference(
        platform: Platform,
        url: &Url,
        by_ref: bool,
    ) -> Option<NsSound> {
        let _ = (url, by_ref);
        platform.never()
    }

    /// `AppKit.NSSound.init(contentsOfFile:byReference:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOfFile:byReference:)")
    )]
    pub fn with_contents_of_file_by_reference(
        platform: Platform,
        path: &str,
        by_ref: bool,
    ) -> Option<NsSound> {
        let _ = (path, by_ref);
        platform.never()
    }

    /// `AppKit.NSSound.init(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, data: &[u8]) -> Option<NsSound> {
        let _ = data;
        platform.never()
    }

    /// `AppKit.NSSound.canInit(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "canInit(with:)"))]
    pub fn can_init(platform: Platform, pasteboard: &NsPasteboard) -> bool {
        let _ = pasteboard;
        platform.never()
    }

    /// `AppKit.NSSound.soundUnfilteredTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "soundUnfilteredTypes")
    )]
    pub fn sound_unfiltered_types(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `AppKit.NSSound.init(pasteboard:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(pasteboard:)"))]
    pub fn with_pasteboard(platform: Platform, pasteboard: &NsPasteboard) -> Option<NsSound> {
        let _ = pasteboard;
        platform.never()
    }

    /// `AppKit.NSSound.write(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "write(to:)"))]
    pub fn write(&self, pasteboard: &NsPasteboard) {
        let _ = pasteboard;
        match self.absent {}
    }

    /// `AppKit.NSSound.play()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "play()"))]
    pub fn play(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSound.pause()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pause()"))]
    pub fn pause(&self) -> bool {
        match self.absent {}
    }
}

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
}

impl NsSound {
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
}

/// `AppKit.NSSpeechRecognizer`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSSpeechRecognizer"))]
pub struct NsSpeechRecognizer {
    pub(crate) absent: Absent,
}

impl Clone for NsSpeechRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSpeechRecognizer {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSpeechRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSpeechRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSpeechRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}
