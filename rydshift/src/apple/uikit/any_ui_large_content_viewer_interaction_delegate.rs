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
    /// `UIKit.UILargeContentViewerInteractionDelegate.largeContentViewerInteraction(_:didEndOn:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "largeContentViewerInteraction(_:didEndOn:at:)")
    )]
    fn large_content_viewer_interaction_did_end_on_at(
        &self,
        main: MainThread,
        interaction: UiLargeContentViewerInteraction,
        item: Option<AnyUiLargeContentViewerItem>,
        point: CgPoint,
    ) {
        let _ = (interaction, item, point);
        main.never()
    }

    /// `UIKit.UILargeContentViewerInteractionDelegate.largeContentViewerInteraction(_:itemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "largeContentViewerInteraction(_:itemAt:)")
    )]
    fn large_content_viewer_interaction_item_at(
        &self,
        main: MainThread,
        interaction: UiLargeContentViewerInteraction,
        point: CgPoint,
    ) -> Option<AnyUiLargeContentViewerItem> {
        let _ = (interaction, point);
        main.never()
    }

    /// `UIKit.UILargeContentViewerInteractionDelegate.viewController(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "viewController(for:)"))]
    fn view_controller(
        &self,
        main: MainThread,
        interaction: UiLargeContentViewerInteraction,
    ) -> UiViewController {
        let _ = interaction;
        main.never()
    }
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
