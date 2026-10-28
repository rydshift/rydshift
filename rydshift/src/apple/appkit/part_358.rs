// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
}

impl NsSpeechRecognizer {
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

impl NsSpellChecker {
    /// `AppKit.NSSpellChecker.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> NsSpellChecker {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.sharedSpellCheckerExists`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sharedSpellCheckerExists")
    )]
    pub fn shared_spell_checker_exists(platform: Platform) -> bool {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.uniqueSpellDocumentTag()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "uniqueSpellDocumentTag()")
    )]
    pub fn unique_spell_document_tag(platform: Platform) -> isize {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.checkSpelling(of:startingAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "checkSpelling(of:startingAt:)")
    )]
    pub fn check_spelling(&self, string_to_check: &str, starting_offset: isize) -> NsRange {
        let _ = (string_to_check, starting_offset);
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.countWords(in:language:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "countWords(in:language:)"))]
    pub fn count_words(&self, string_to_count: &str, language: Option<&str>) -> isize {
        let _ = (string_to_count, language);
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.userQuotesArray(forLanguage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "userQuotesArray(forLanguage:)")
    )]
    pub fn user_quotes_array(&self, language: &str) -> Vec<String> {
        let _ = language;
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.updateSpellingPanel(withMisspelledWord:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateSpellingPanel(withMisspelledWord:)")
    )]
    pub fn update_spelling_panel(&self, word: &str) {
        let _ = word;
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.spellingPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spellingPanel"))]
    pub fn spelling_panel(&self) -> NsPanel {
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView"))]
    pub fn accessory_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSpellChecker.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView", set))]
    pub fn set_accessory_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }
}
