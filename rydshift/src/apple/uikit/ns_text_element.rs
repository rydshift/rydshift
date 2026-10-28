// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.NSTextElement`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextElement"))]
pub struct NsTextElement {
    pub(crate) absent: Absent,
}

impl Clone for NsTextElement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextElement {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextElement> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextElement) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextElement {
    /// `UIKit.NSTextElement.init(textContentManager:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textContentManager:)"))]
    pub fn with_text_content_manager(
        platform: Platform,
        text_content_manager: Option<&NsTextContentManager>,
    ) -> NsTextElement {
        let _ = text_content_manager;
        platform.never()
    }

    /// `UIKit.NSTextElement.textContentManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContentManager"))]
    pub fn text_content_manager(&self) -> Option<NsTextContentManager> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextElement.textContentManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContentManager", set))]
    pub fn set_text_content_manager(&self, value: Option<&NsTextContentManager>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextElement.elementRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "elementRange"))]
    pub fn element_range(&self) -> Option<NsTextRange> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextElement.elementRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "elementRange", set))]
    pub fn set_element_range(&self, value: Option<&NsTextRange>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextElement.childElements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "childElements"))]
    pub fn child_elements(&self) -> Vec<NsTextElement> {
        match self.absent {}
    }

    /// `UIKit.NSTextElement.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parent"))]
    pub fn parent(&self) -> Option<NsTextElement> {
        match self.absent {}
    }

    /// `UIKit.NSTextElement.isRepresentedElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRepresentedElement"))]
    pub fn is_represented_element(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSTextElement.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextElement {
        platform.never()
    }
}

/// `UIKit.NSTextLayoutFragment`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextLayoutFragment"))]
pub struct NsTextLayoutFragment {
    pub(crate) absent: Absent,
}

impl Clone for NsTextLayoutFragment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextLayoutFragment {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextLayoutFragment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextLayoutFragment> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextLayoutFragment) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextLayoutFragment {
    /// `UIKit.NSTextLayoutFragment.init(textElement:range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textElement:range:)"))]
    pub fn with_text_element_range(
        platform: Platform,
        text_element: &NsTextElement,
        range_in_element: Option<&NsTextRange>,
    ) -> NsTextLayoutFragment {
        let _ = (text_element, range_in_element);
        platform.never()
    }

    /// `UIKit.NSTextLayoutFragment.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextLayoutFragment> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSTextLayoutFragment.textLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLayoutManager"))]
    pub fn text_layout_manager(&self) -> Option<NsTextLayoutManager> {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.textElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textElement"))]
    pub fn text_element(&self) -> Option<NsTextElement> {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.rangeInElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeInElement"))]
    pub fn range_in_element(&self) -> NsTextRange {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.textLineFragments`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLineFragments"))]
    pub fn text_line_fragments(&self) -> Vec<NsTextLineFragment> {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.textLineFragment(forVerticalOffset:requiresExactMatch:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textLineFragment(forVerticalOffset:requiresExactMatch:)")
    )]
    pub fn text_line_fragment(
        &self,
        vertical_offset: f64,
        requires_exact_match: bool,
    ) -> Option<NsTextLineFragment> {
        let _ = (vertical_offset, requires_exact_match);
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.layoutQueue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutQueue"))]
    pub fn layout_queue(&self) -> Option<OperationQueue> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextLayoutFragment.layoutQueue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutQueue", set))]
    pub fn set_layout_queue(&self, value: Option<&OperationQueue>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> NsTextLayoutFragmentState {
        match self.absent {}
    }
}
