// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextLayoutFragmentState {
    /// `UIKit.NSTextLayoutFragment.State.none`.
    pub const NONE: NsTextLayoutFragmentState = NsTextLayoutFragmentState(0);

    /// `UIKit.NSTextLayoutFragment.State.estimatedUsageBounds`.
    pub const ESTIMATED_USAGE_BOUNDS: NsTextLayoutFragmentState = NsTextLayoutFragmentState(1);

    /// `UIKit.NSTextLayoutFragment.State.calculatedUsageBounds`.
    pub const CALCULATED_USAGE_BOUNDS: NsTextLayoutFragmentState = NsTextLayoutFragmentState(2);

    /// `UIKit.NSTextLayoutFragment.State.layoutAvailable`.
    pub const LAYOUT_AVAILABLE: NsTextLayoutFragmentState = NsTextLayoutFragmentState(3);
}

/// `UIKit.NSTextLayoutManager`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextLayoutManager"))]
pub struct NsTextLayoutManager {
    pub(crate) absent: Absent,
}

impl Clone for NsTextLayoutManager {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextLayoutManager {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextLayoutManager> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextLayoutManager) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextLayoutManager {
    /// `UIKit.NSTextLayoutManager.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextLayoutManager {
        platform.never()
    }

    /// `UIKit.NSTextLayoutManager.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextLayoutManager> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSTextLayoutManager.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsTextLayoutManagerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextLayoutManager.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsTextLayoutManagerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.usesFontLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontLeading"))]
    pub fn uses_font_leading(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextLayoutManager.usesFontLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontLeading", set))]
    pub fn set_uses_font_leading(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.limitsLayoutForSuspiciousContents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "limitsLayoutForSuspiciousContents")
    )]
    pub fn limits_layout_for_suspicious_contents(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextLayoutManager.limitsLayoutForSuspiciousContents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "limitsLayoutForSuspiciousContents", set)
    )]
    pub fn set_limits_layout_for_suspicious_contents(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.usesHyphenation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesHyphenation"))]
    pub fn uses_hyphenation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextLayoutManager.usesHyphenation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesHyphenation", set))]
    pub fn set_uses_hyphenation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsTextLayoutManager {
    /// `UIKit.NSTextLayoutManager.resolvesNaturalAlignmentWithBaseWritingDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "resolvesNaturalAlignmentWithBaseWritingDirection",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn resolves_natural_alignment_with_base_writing_direction(
        &self,
        since: SinceIos26_0Catalyst26_0,
    ) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.NSTextLayoutManager.resolvesNaturalAlignmentWithBaseWritingDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "resolvesNaturalAlignmentWithBaseWritingDirection",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_resolves_natural_alignment_with_base_writing_direction(
        &self,
        since: SinceIos26_0Catalyst26_0,
        value: bool,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.textContentManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContentManager"))]
    pub fn text_content_manager(&self) -> Option<NsTextContentManager> {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.replace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replace(_:)"))]
    pub fn replace(&self, text_content_manager: &NsTextContentManager) {
        let _ = text_content_manager;
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.textContainer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainer"))]
    pub fn text_container(&self) -> Option<NsTextContainer> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextLayoutManager.textContainer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainer", set))]
    pub fn set_text_container(&self, value: Option<&NsTextContainer>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.usageBoundsForTextContainer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usageBoundsForTextContainer")
    )]
    pub fn usage_bounds_for_text_container(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.textViewportLayoutController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textViewportLayoutController")
    )]
    pub fn text_viewport_layout_controller(&self) -> NsTextViewportLayoutController {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.layoutQueue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutQueue"))]
    pub fn layout_queue(&self) -> Option<OperationQueue> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextLayoutManager.layoutQueue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutQueue", set))]
    pub fn set_layout_queue(&self, value: Option<&OperationQueue>) {
        let _ = value;
        match self.absent {}
    }
}
