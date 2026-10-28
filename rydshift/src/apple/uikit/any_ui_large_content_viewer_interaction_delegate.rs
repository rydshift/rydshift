// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UILargeContentViewerInteractionDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UILargeContentViewerInteractionDelegate", main_actor)
)]
pub struct AnyUiLargeContentViewerInteractionDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiLargeContentViewerInteractionDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiLargeContentViewerInteractionDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiLargeContentViewerInteractionDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiLargeContentViewerInteractionDelegate {
    /// An object that conforms to `UIKit.UILargeContentViewerInteractionDelegate` by `value`'s impl of `UiLargeContentViewerInteractionDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiLargeContentViewerInteractionDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiLargeContentViewerInteractionDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UILargeContentViewerInteractionDelegate`, which a type conforms to through an adapter: `AnyUiLargeContentViewerInteractionDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UILargeContentViewerInteractionDelegate")
)]
pub trait UiLargeContentViewerInteractionDelegate: Sized + 'static {
    optional_requirement!("largeContentViewerInteraction(_:didEndOn:at:)" fn large_content_viewer_interaction_did_end_on_at(&self, main: MainThread, interaction: UiLargeContentViewerInteraction, item: Option<AnyUiLargeContentViewerItem>, point: CgPoint));
    optional_requirement!("largeContentViewerInteraction(_:itemAt:)" fn large_content_viewer_interaction_item_at(&self, main: MainThread, interaction: UiLargeContentViewerInteraction, point: CgPoint) -> Option<AnyUiLargeContentViewerItem>);
    optional_requirement!("viewController(for:)" fn view_controller(&self, main: MainThread, interaction: UiLargeContentViewerInteraction) -> UiViewController);
}

/// `any UIKit.UILargeContentViewerItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UILargeContentViewerItem", main_actor)
)]
pub struct AnyUiLargeContentViewerItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiLargeContentViewerItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiLargeContentViewerItem {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiLargeContentViewerItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UILayoutGuide`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UILayoutGuide", main_actor)
)]
pub struct UiLayoutGuide {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiLayoutGuide {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiLayoutGuide {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UILayoutGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiLayoutGuide> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiLayoutGuide) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiLayoutGuide {
    /// `UIKit.UILayoutGuide.constraintsAffectingLayout(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraintsAffectingLayout(for:)")
    )]
    pub fn constraints_affecting_layout(
        &self,
        axis: NsLayoutConstraintAxis,
    ) -> Vec<NsLayoutConstraint> {
        let _ = axis;
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.hasAmbiguousLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasAmbiguousLayout"))]
    pub fn has_ambiguous_layout(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.layoutFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutFrame"))]
    pub fn layout_frame(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.owningView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "owningView"))]
    pub fn owning_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UILayoutGuide.owningView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "owningView", set))]
    pub fn set_owning_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// Sets `UIKit.UILayoutGuide.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.leadingAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leadingAnchor"))]
    pub fn leading_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.trailingAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailingAnchor"))]
    pub fn trailing_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.leftAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftAnchor"))]
    pub fn left_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }
}
