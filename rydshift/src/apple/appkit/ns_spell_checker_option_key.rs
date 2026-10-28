// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSSpellChecker.OptionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSSpellChecker.OptionKey")
)]
pub struct NsSpellCheckerOptionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsSpellCheckerOptionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSpellCheckerOptionKey {
    /// `AppKit.NSSpellChecker.OptionKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsSpellCheckerOptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSSpellChecker.OptionKey.orthography`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "orthography"))]
    pub fn orthography(platform: Platform) -> NsSpellCheckerOptionKey {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.OptionKey.quotes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "quotes"))]
    pub fn quotes(platform: Platform) -> NsSpellCheckerOptionKey {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.OptionKey.replacements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "replacements"))]
    pub fn replacements(platform: Platform) -> NsSpellCheckerOptionKey {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.OptionKey.referenceDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "referenceDate"))]
    pub fn reference_date(platform: Platform) -> NsSpellCheckerOptionKey {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.OptionKey.referenceTimeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "referenceTimeZone"))]
    pub fn reference_time_zone(platform: Platform) -> NsSpellCheckerOptionKey {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.OptionKey.documentURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "documentURL"))]
    pub fn document_url(platform: Platform) -> NsSpellCheckerOptionKey {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.OptionKey.documentTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "documentTitle"))]
    pub fn document_title(platform: Platform) -> NsSpellCheckerOptionKey {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.OptionKey.documentAuthor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "documentAuthor"))]
    pub fn document_author(platform: Platform) -> NsSpellCheckerOptionKey {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.OptionKey.regularExpressions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "regularExpressions"))]
    pub fn regular_expressions(platform: Platform) -> NsSpellCheckerOptionKey {
        platform.never()
    }
}

impl NsSpellCheckerOptionKey {
    /// `AppKit.NSSpellChecker.OptionKey.selectedRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selectedRange"))]
    pub fn selected_range(platform: Platform) -> NsSpellCheckerOptionKey {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.OptionKey.generateInlinePredictionsKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "generateInlinePredictionsKey")
    )]
    pub fn generate_inline_predictions_key(platform: Platform) -> NsSpellCheckerOptionKey {
        platform.never()
    }
}

/// `AppKit.NSSplitView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSplitView", main_actor)
)]
pub struct NsSplitView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSplitView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSplitView {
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

    /// The value, where `object` is a `AppKit.NSSplitView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSplitView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSplitView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSplitView {
    /// `AppKit.NSSplitView.isVertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVertical"))]
    pub fn is_vertical(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitView.isVertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVertical", set))]
    pub fn set_is_vertical(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitView.dividerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dividerStyle"))]
    pub fn divider_style(&self) -> NsSplitViewDividerStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitView.dividerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dividerStyle", set))]
    pub fn set_divider_style(&self, value: NsSplitViewDividerStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitView.drawDivider(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawDivider(in:)"))]
    pub fn draw_divider(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSSplitView.dividerColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dividerColor"))]
    pub fn divider_color(&self) -> NsColor {
        match self.absent {}
    }

    /// `AppKit.NSSplitView.dividerThickness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dividerThickness"))]
    pub fn divider_thickness(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSSplitView.adjustSubviews()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "adjustSubviews()"))]
    pub fn adjust_subviews(&self) {
        match self.absent {}
    }

    /// `AppKit.NSSplitView.isSubviewCollapsed(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isSubviewCollapsed(_:)"))]
    pub fn is_subview_collapsed(&self, subview: &NsView) -> bool {
        let _ = subview;
        match self.absent {}
    }

    /// `AppKit.NSSplitView.minPossiblePositionOfDivider(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "minPossiblePositionOfDivider(at:)")
    )]
    pub fn min_possible_position_of_divider(&self, divider_index: isize) -> f64 {
        let _ = divider_index;
        match self.absent {}
    }
}
