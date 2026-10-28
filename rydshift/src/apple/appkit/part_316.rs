// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsText {
    /// `AppKit.NSText.alignLeft(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "alignLeft(_:)"))]
    pub fn align_left(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.alignRight(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "alignRight(_:)"))]
    pub fn align_right(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.alignCenter(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "alignCenter(_:)"))]
    pub fn align_center(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "subscript(_:)"))]
    pub fn subscript(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.superscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "superscript(_:)"))]
    pub fn superscript(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.underline(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "underline(_:)"))]
    pub fn underline(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.unscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unscript(_:)"))]
    pub fn unscript(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.showGuessPanel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "showGuessPanel(_:)"))]
    pub fn show_guess_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.checkSpelling(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "checkSpelling(_:)"))]
    pub fn check_spelling(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.toggleRuler(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toggleRuler(_:)"))]
    pub fn toggle_ruler(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsText {
    /// `AppKit.NSText.didBeginEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didBeginEditingNotification")
    )]
    pub fn did_begin_editing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSText.didEndEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didEndEditingNotification")
    )]
    pub fn did_end_editing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSText.didChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeNotification")
    )]
    pub fn did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSText.movementUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "movementUserInfoKey")
    )]
    pub fn movement_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `AppKit.NSText.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsText {
        main.never()
    }
}

/// `AppKit.NSTextAlignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSTextAlignment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "right"))]
    Right,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "justified"))]
    Justified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "natural"))]
    Natural,
}

/// `AppKit.NSTextAlternatives`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextAlternatives"))]
pub struct NsTextAlternatives {
    pub(crate) absent: Absent,
}

impl Clone for NsTextAlternatives {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextAlternatives {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextAlternatives`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextAlternatives> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextAlternatives) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextAlternatives {
    /// `AppKit.NSTextAlternatives.init(primaryString:alternativeStrings:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(primaryString:alternativeStrings:)")
    )]
    pub fn with_primary_string_alternative_strings(
        platform: Platform,
        primary_string: &str,
        alternative_strings: &[&str],
    ) -> NsTextAlternatives {
        let _ = (primary_string, alternative_strings);
        platform.never()
    }

    /// `AppKit.NSTextAlternatives.primaryString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryString"))]
    pub fn primary_string(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSTextAlternatives.alternativeStrings`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternativeStrings"))]
    pub fn alternative_strings(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `AppKit.NSTextAlternatives.noteSelectedAlternativeString(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "noteSelectedAlternativeString(_:)")
    )]
    pub fn note_selected_alternative_string(&self, alternative_string: &str) {
        let _ = alternative_string;
        match self.absent {}
    }

    /// `AppKit.NSTextAlternatives.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextAlternatives> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSTextAlternatives.selectedAlternativeStringNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectedAlternativeStringNotification")
    )]
    pub fn selected_alternative_string_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSTextAlternatives.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextAlternatives {
        platform.never()
    }
}
