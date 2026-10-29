// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIScribbleInteractionDelegate`, which a type conforms to through an adapter: `AnyUiScribbleInteractionDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIScribbleInteractionDelegate")
)]
pub trait UiScribbleInteractionDelegate: Sized + 'static {
    /// `UIKit.UIScribbleInteractionDelegate.scribbleInteraction(_:shouldBeginAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scribbleInteraction(_:shouldBeginAt:)")
    )]
    fn scribble_interaction(
        &self,
        main: MainThread,
        interaction: UiScribbleInteraction,
        location: CgPoint,
    ) -> bool {
        let _ = (interaction, location);
        main.never()
    }

    /// `UIKit.UIScribbleInteractionDelegate.scribbleInteractionDidFinishWriting(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scribbleInteractionDidFinishWriting(_:)")
    )]
    fn scribble_interaction_did_finish_writing(
        &self,
        main: MainThread,
        interaction: UiScribbleInteraction,
    ) {
        let _ = interaction;
        main.never()
    }

    /// `UIKit.UIScribbleInteractionDelegate.scribbleInteractionShouldDelayFocus(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scribbleInteractionShouldDelayFocus(_:)")
    )]
    fn scribble_interaction_should_delay_focus(
        &self,
        main: MainThread,
        interaction: UiScribbleInteraction,
    ) -> bool {
        let _ = interaction;
        main.never()
    }

    /// `UIKit.UIScribbleInteractionDelegate.scribbleInteractionWillBeginWriting(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scribbleInteractionWillBeginWriting(_:)")
    )]
    fn scribble_interaction_will_begin_writing(
        &self,
        main: MainThread,
        interaction: UiScribbleInteraction,
    ) {
        let _ = interaction;
        main.never()
    }
}

/// `UIKit.UIScrollType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIScrollType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiScrollType(pub usize);

impl UiScrollType {
    /// `UIKit.UIScrollType.discrete`.
    pub const DISCRETE: UiScrollType = UiScrollType(0);

    /// `UIKit.UIScrollType.continuous`.
    pub const CONTINUOUS: UiScrollType = UiScrollType(1);
}

/// `UIKit.UIScrollTypeMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIScrollTypeMask", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiScrollTypeMask(pub isize);

impl std::ops::BitOr for UiScrollTypeMask {
    type Output = UiScrollTypeMask;

    fn bitor(self, other: UiScrollTypeMask) -> UiScrollTypeMask {
        UiScrollTypeMask(self.0 | other.0)
    }
}

impl UiScrollTypeMask {
    /// `UIKit.UIScrollTypeMask.discrete`.
    pub const DISCRETE: UiScrollTypeMask = UiScrollTypeMask(1);

    /// `UIKit.UIScrollTypeMask.continuous`.
    pub const CONTINUOUS: UiScrollTypeMask = UiScrollTypeMask(2);

    /// `UIKit.UIScrollTypeMask.all`.
    pub const ALL: UiScrollTypeMask = UiScrollTypeMask(3);
}

/// `UIKit.UIScrollView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIScrollView", main_actor)
)]
pub struct UiScrollView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiScrollView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiScrollView {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIScrollView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiScrollView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiScrollView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiScrollView {
    /// `UIKit.UIScrollView.contentOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentOffset"))]
    pub fn content_offset(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.contentOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentOffset", set))]
    pub fn set_content_offset(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.contentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentSize"))]
    pub fn content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.contentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentSize", set))]
    pub fn set_content_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.contentInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInset"))]
    pub fn content_inset(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.contentInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInset", set))]
    pub fn set_content_inset(&self, value: UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.contentAlignmentPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentAlignmentPoint"))]
    pub fn content_alignment_point(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.contentAlignmentPoint`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentAlignmentPoint", set)
    )]
    pub fn set_content_alignment_point(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.adjustedContentInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "adjustedContentInset"))]
    pub fn adjusted_content_inset(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.adjustedContentInsetDidChange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "adjustedContentInsetDidChange()")
    )]
    pub fn adjusted_content_inset_did_change(&self) {
        match self.absent {}
    }
}
