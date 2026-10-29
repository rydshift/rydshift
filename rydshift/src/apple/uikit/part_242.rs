// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `UIKit.UILabel.adjustsFontForContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adjustsFontForContentSizeCategory")
    )]
    pub fn adjusts_font_for_content_size_category(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.adjustsFontForContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adjustsFontForContentSizeCategory", set)
    )]
    pub fn set_adjusts_font_for_content_size_category(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.sizingRule`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sizingRule"))]
    pub fn sizing_rule(&self) -> UiLetterformAwareSizingRule {
        match self.absent {}
    }
}

impl UiLabel {
    /// Sets `UIKit.UILabel.sizingRule`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sizingRule", set))]
    pub fn set_sizing_rule(&self, value: UiLetterformAwareSizingRule) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UILabelVibrancy`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UILabelVibrancy"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiLabelVibrancy(pub isize);

impl UiLabelVibrancy {
    /// `UIKit.UILabelVibrancy.none`.
    pub const NONE: UiLabelVibrancy = UiLabelVibrancy(0);

    /// `UIKit.UILabelVibrancy.automatic`.
    pub const AUTOMATIC: UiLabelVibrancy = UiLabelVibrancy(1);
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
    /// `UIKit.UILargeContentViewerInteraction.init(delegate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(delegate:)"))]
    pub fn with_delegate(
        main: MainThread,
        delegate: Option<&AnyUiLargeContentViewerInteractionDelegate>,
    ) -> UiLargeContentViewerInteraction {
        let _ = delegate;
        main.never()
    }

    /// `UIKit.UILargeContentViewerInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiLargeContentViewerInteractionDelegate> {
        match self.absent {}
    }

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
        rydshift_tool::apple(static_property = "enabledStatusDidChangeNotification", nonisolated)
    )]
    pub fn enabled_status_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UILargeContentViewerInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiLargeContentViewerInteraction {
        main.never()
    }

    /// `UIKit.UILargeContentViewerInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UILargeContentViewerInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UILargeContentViewerInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}
