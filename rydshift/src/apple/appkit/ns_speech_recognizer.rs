// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsSpeechRecognizer {
    /// `AppKit.NSSpeechRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Option<NsSpeechRecognizer> {
        platform.never()
    }

    /// `AppKit.NSSpeechRecognizer.startListening()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "startListening()"))]
    pub fn start_listening(&self) {
        match self.absent {}
    }

    /// `AppKit.NSSpeechRecognizer.stopListening()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stopListening()"))]
    pub fn stop_listening(&self) {
        match self.absent {}
    }

    /// `AppKit.NSSpeechRecognizer.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsSpeechRecognizerDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSpeechRecognizer.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsSpeechRecognizerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSpeechRecognizer.commands`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "commands"))]
    pub fn commands(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSpeechRecognizer.commands`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "commands", set))]
    pub fn set_commands(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSpeechRecognizer.displayedCommandsTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayedCommandsTitle"))]
    pub fn displayed_commands_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSpeechRecognizer.displayedCommandsTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "displayedCommandsTitle", set)
    )]
    pub fn set_displayed_commands_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSpeechRecognizer.listensInForegroundOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "listensInForegroundOnly"))]
    pub fn listens_in_foreground_only(&self) -> bool {
        match self.absent {}
    }
}

impl NsSpeechRecognizer {
    /// Sets `AppKit.NSSpeechRecognizer.listensInForegroundOnly`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "listensInForegroundOnly", set)
    )]
    pub fn set_listens_in_foreground_only(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSpeechRecognizer.blocksOtherRecognizers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "blocksOtherRecognizers"))]
    pub fn blocks_other_recognizers(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSpeechRecognizer.blocksOtherRecognizers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "blocksOtherRecognizers", set)
    )]
    pub fn set_blocks_other_recognizers(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `any AppKit.NSSpeechRecognizerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSSpeechRecognizerDelegate")
)]
pub struct AnyNsSpeechRecognizerDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsSpeechRecognizerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsSpeechRecognizerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsSpeechRecognizerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsSpeechRecognizerDelegate {
    /// An object that conforms to `AppKit.NSSpeechRecognizerDelegate` by `value`'s impl of `NsSpeechRecognizerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsSpeechRecognizerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsSpeechRecognizerDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSSpeechRecognizerDelegate`, which a type conforms to through an adapter: `AnyNsSpeechRecognizerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSSpeechRecognizerDelegate")
)]
pub trait NsSpeechRecognizerDelegate: Sized + 'static {
    /// `AppKit.NSSpeechRecognizerDelegate.speechRecognizer(_:didRecognizeCommand:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "speechRecognizer(_:didRecognizeCommand:)")
    )]
    fn speech_recognizer(&self, main: MainThread, sender: NsSpeechRecognizer, command: String) {
        let _ = (sender, command);
        main.never()
    }
}

/// `AppKit.NSSpellChecker`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSSpellChecker"))]
pub struct NsSpellChecker {
    pub(crate) absent: Absent,
}

impl Clone for NsSpellChecker {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSpellChecker {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSpellChecker`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSpellChecker> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSpellChecker) -> bool {
        let _ = other;
        match self.absent {}
    }
}
