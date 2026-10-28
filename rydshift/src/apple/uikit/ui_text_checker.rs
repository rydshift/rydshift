// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITextChecker`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextChecker", main_actor)
)]
pub struct UiTextChecker {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextChecker {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextChecker {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextChecker`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextChecker> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextChecker) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextChecker {
    /// `UIKit.UITextChecker.rangeOfMisspelledWord(in:range:startingAt:wrap:language:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rangeOfMisspelledWord(in:range:startingAt:wrap:language:)")
    )]
    pub fn range_of_misspelled_word(
        &self,
        string_to_check: &str,
        range: NsRange,
        starting_offset: isize,
        wrap_flag: bool,
        language: &str,
    ) -> NsRange {
        let _ = (string_to_check, range, starting_offset, wrap_flag, language);
        match self.absent {}
    }

    /// `UIKit.UITextChecker.guesses(forWordRange:in:language:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "guesses(forWordRange:in:language:)")
    )]
    pub fn guesses(&self, range: NsRange, string: &str, language: &str) -> Option<Vec<String>> {
        let _ = (range, string, language);
        match self.absent {}
    }

    /// `UIKit.UITextChecker.completions(forPartialWordRange:in:language:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "completions(forPartialWordRange:in:language:)")
    )]
    pub fn completions(&self, range: NsRange, string: &str, language: &str) -> Option<Vec<String>> {
        let _ = (range, string, language);
        match self.absent {}
    }

    /// `UIKit.UITextChecker.ignoreWord(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ignoreWord(_:)"))]
    pub fn ignore_word(&self, word_to_ignore: &str) {
        let _ = word_to_ignore;
        match self.absent {}
    }

    /// `UIKit.UITextChecker.ignoredWords`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ignoredWords"))]
    pub fn ignored_words(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextChecker.ignoredWords`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ignoredWords", set))]
    pub fn set_ignored_words(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextChecker.learnWord(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "learnWord(_:)"))]
    pub fn learn_word(main: MainThread, word: &str) {
        let _ = word;
        main.never()
    }

    /// `UIKit.UITextChecker.hasLearnedWord(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "hasLearnedWord(_:)"))]
    pub fn has_learned_word(main: MainThread, word: &str) -> bool {
        let _ = word;
        main.never()
    }

    /// `UIKit.UITextChecker.unlearnWord(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "unlearnWord(_:)"))]
    pub fn unlearn_word(main: MainThread, word: &str) {
        let _ = word;
        main.never()
    }

    /// `UIKit.UITextChecker.availableLanguages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "availableLanguages"))]
    pub fn available_languages(main: MainThread) -> Vec<String> {
        main.never()
    }
}

impl UiTextChecker {
    /// `UIKit.UITextChecker.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextChecker {
        main.never()
    }
}

/// `UIKit.UITextContentType`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UITextContentType"))]
pub struct UiTextContentType {
    pub(crate) absent: Absent,
}

impl Clone for UiTextContentType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTextContentType {
    /// `UIKit.UITextContentType.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiTextContentType {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UITextContentType.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> UiTextContentType {
        platform.never()
    }

    /// `UIKit.UITextContentType.namePrefix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "namePrefix"))]
    pub fn name_prefix(platform: Platform) -> UiTextContentType {
        platform.never()
    }

    /// `UIKit.UITextContentType.givenName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "givenName"))]
    pub fn given_name(platform: Platform) -> UiTextContentType {
        platform.never()
    }

    /// `UIKit.UITextContentType.middleName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "middleName"))]
    pub fn middle_name(platform: Platform) -> UiTextContentType {
        platform.never()
    }

    /// `UIKit.UITextContentType.familyName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "familyName"))]
    pub fn family_name(platform: Platform) -> UiTextContentType {
        platform.never()
    }

    /// `UIKit.UITextContentType.nameSuffix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nameSuffix"))]
    pub fn name_suffix(platform: Platform) -> UiTextContentType {
        platform.never()
    }

    /// `UIKit.UITextContentType.nickname`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nickname"))]
    pub fn nickname(platform: Platform) -> UiTextContentType {
        platform.never()
    }

    /// `UIKit.UITextContentType.jobTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "jobTitle"))]
    pub fn job_title(platform: Platform) -> UiTextContentType {
        platform.never()
    }

    /// `UIKit.UITextContentType.organizationName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "organizationName"))]
    pub fn organization_name(platform: Platform) -> UiTextContentType {
        platform.never()
    }
}
