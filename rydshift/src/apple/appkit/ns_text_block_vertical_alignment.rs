// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTextBlock.VerticalAlignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTextBlock.VerticalAlignment")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextBlockVerticalAlignment(pub usize);

impl NsTextBlockVerticalAlignment {
    /// `AppKit.NSTextBlock.VerticalAlignment.topAlignment`.
    pub const TOP_ALIGNMENT: NsTextBlockVerticalAlignment = NsTextBlockVerticalAlignment(0);

    /// `AppKit.NSTextBlock.VerticalAlignment.middleAlignment`.
    pub const MIDDLE_ALIGNMENT: NsTextBlockVerticalAlignment = NsTextBlockVerticalAlignment(1);

    /// `AppKit.NSTextBlock.VerticalAlignment.bottomAlignment`.
    pub const BOTTOM_ALIGNMENT: NsTextBlockVerticalAlignment = NsTextBlockVerticalAlignment(2);

    /// `AppKit.NSTextBlock.VerticalAlignment.baselineAlignment`.
    pub const BASELINE_ALIGNMENT: NsTextBlockVerticalAlignment = NsTextBlockVerticalAlignment(3);
}

/// `any AppKit.NSTextCheckingClient`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTextCheckingClient")
)]
pub struct AnyNsTextCheckingClient {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextCheckingClient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextCheckingClient {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextCheckingClient) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSTextCheckingController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTextCheckingController")
)]
pub struct NsTextCheckingController {
    pub(crate) absent: Absent,
}

impl Clone for NsTextCheckingController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextCheckingController {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextCheckingController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextCheckingController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextCheckingController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextCheckingController {
    /// `AppKit.NSTextCheckingController.init(client:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(client:)"))]
    pub fn with_client(
        platform: Platform,
        client: &AnyNsTextCheckingClient,
    ) -> NsTextCheckingController {
        let _ = client;
        platform.never()
    }

    /// `AppKit.NSTextCheckingController.client`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "client"))]
    pub fn client(&self) -> AnyNsTextCheckingClient {
        match self.absent {}
    }

    /// `AppKit.NSTextCheckingController.invalidate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidate()"))]
    pub fn invalidate(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextCheckingController.didChangeText(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didChangeText(in:)"))]
    pub fn did_change_text(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSTextCheckingController.insertedText(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertedText(in:)"))]
    pub fn inserted_text(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSTextCheckingController.didChangeSelectedRange()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didChangeSelectedRange()"))]
    pub fn did_change_selected_range(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextCheckingController.considerTextChecking(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "considerTextChecking(for:)"))]
    pub fn consider_text_checking(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSTextCheckingController.checkTextInSelection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "checkTextInSelection(_:)"))]
    pub fn check_text_in_selection(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextCheckingController.checkTextInDocument(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "checkTextInDocument(_:)"))]
    pub fn check_text_in_document(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextCheckingController.orderFrontSubstitutionsPanel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "orderFrontSubstitutionsPanel(_:)")
    )]
    pub fn order_front_substitutions_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsTextCheckingController {
    /// `AppKit.NSTextCheckingController.checkSpelling(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "checkSpelling(_:)"))]
    pub fn check_spelling(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextCheckingController.showGuessPanel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "showGuessPanel(_:)"))]
    pub fn show_guess_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextCheckingController.changeSpelling(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "changeSpelling(_:)"))]
    pub fn change_spelling(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextCheckingController.ignoreSpelling(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ignoreSpelling(_:)"))]
    pub fn ignore_spelling(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextCheckingController.updateCandidates()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateCandidates()"))]
    pub fn update_candidates(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextCheckingController.validAnnotations()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validAnnotations()"))]
    pub fn valid_annotations(&self) -> Vec<NsAttributedStringKey> {
        match self.absent {}
    }

    /// `AppKit.NSTextCheckingController.spellCheckerDocumentTag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spellCheckerDocumentTag"))]
    pub fn spell_checker_document_tag(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextCheckingController.spellCheckerDocumentTag`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "spellCheckerDocumentTag", set)
    )]
    pub fn set_spell_checker_document_tag(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }
}
