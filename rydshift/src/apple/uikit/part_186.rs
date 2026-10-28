// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiLabel {
    /// `UIKit.UILabel.baselineAdjustment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baselineAdjustment"))]
    pub fn baseline_adjustment(&self) -> UiBaselineAdjustment {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.baselineAdjustment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baselineAdjustment", set))]
    pub fn set_baseline_adjustment(&self, value: UiBaselineAdjustment) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.minimumScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumScaleFactor"))]
    pub fn minimum_scale_factor(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.minimumScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumScaleFactor", set))]
    pub fn set_minimum_scale_factor(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation")
    )]
    pub fn allows_default_tightening_for_truncation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation", set)
    )]
    pub fn set_allows_default_tightening_for_truncation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.lineBreakStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakStrategy"))]
    pub fn line_break_strategy(&self) -> NsParagraphStyleLineBreakStrategy {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.lineBreakStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakStrategy", set))]
    pub fn set_line_break_strategy(&self, value: &NsParagraphStyleLineBreakStrategy) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.textRect(forBounds:limitedToNumberOfLines:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textRect(forBounds:limitedToNumberOfLines:)")
    )]
    pub fn text_rect(&self, bounds: CgRect, number_of_lines: isize) -> CgRect {
        let _ = (bounds, number_of_lines);
        match self.absent {}
    }

    /// `UIKit.UILabel.drawText(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawText(in:)"))]
    pub fn draw_text(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }
}

impl UiLabel {
    /// `UIKit.UILabel.preferredMaxLayoutWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredMaxLayoutWidth"))]
    pub fn preferred_max_layout_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.preferredMaxLayoutWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredMaxLayoutWidth", set)
    )]
    pub fn set_preferred_max_layout_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.showsExpansionTextWhenTruncated`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsExpansionTextWhenTruncated")
    )]
    pub fn shows_expansion_text_when_truncated(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.showsExpansionTextWhenTruncated`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsExpansionTextWhenTruncated", set)
    )]
    pub fn set_shows_expansion_text_when_truncated(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiLabel {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UILabel.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiLabel> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UILabel.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiLabel {
        main.never()
    }
}

/// `UIKit.UILabelVibrancy`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UILabelVibrancy"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiLabelVibrancy {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
}

/// `UIKit.UILargeContentViewerInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UILargeContentViewerInteraction", main_actor)
)]
pub struct UiLargeContentViewerInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiLargeContentViewerInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiLargeContentViewerInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UILargeContentViewerInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiLargeContentViewerInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiLargeContentViewerInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiLargeContentViewerInteraction {
    /// `UIKit.UILargeContentViewerInteraction.gestureRecognizerForExclusionRelationship`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "gestureRecognizerForExclusionRelationship")
    )]
    pub fn gesture_recognizer_for_exclusion_relationship(&self) -> UiGestureRecognizer {
        match self.absent {}
    }

    /// `UIKit.UILargeContentViewerInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isEnabled"))]
    pub fn is_enabled(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UILargeContentViewerInteraction.enabledStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "enabledStatusDidChangeNotification")
    )]
    pub fn enabled_status_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UILargeContentViewerInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiLargeContentViewerInteraction {
        main.never()
    }
}
