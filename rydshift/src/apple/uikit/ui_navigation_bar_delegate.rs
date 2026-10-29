// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UINavigationBarDelegate`, which a type conforms to through an adapter: `AnyUiNavigationBarDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UINavigationBarDelegate")
)]
pub trait UiNavigationBarDelegate: Sized + 'static {
    /// `UIKit.UINavigationBarDelegate.navigationBar(_:didPop:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "navigationBar(_:didPop:)")
    )]
    fn navigation_bar_did_pop(
        &self,
        main: MainThread,
        navigation_bar: UiNavigationBar,
        item: UiNavigationItem,
    ) {
        let _ = (navigation_bar, item);
        main.never()
    }

    /// `UIKit.UINavigationBarDelegate.navigationBar(_:didPush:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "navigationBar(_:didPush:)")
    )]
    fn navigation_bar_did_push(
        &self,
        main: MainThread,
        navigation_bar: UiNavigationBar,
        item: UiNavigationItem,
    ) {
        let _ = (navigation_bar, item);
        main.never()
    }

    /// `UIKit.UINavigationBarDelegate.navigationBarNSToolbarSection(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "navigationBarNSToolbarSection(_:)")
    )]
    fn navigation_bar_ns_toolbar_section(
        &self,
        main: MainThread,
        navigation_bar: UiNavigationBar,
    ) -> UiNavigationBarNsToolbarSection {
        let _ = navigation_bar;
        main.never()
    }

    /// `UIKit.UINavigationBarDelegate.navigationBar(_:shouldPop:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "navigationBar(_:shouldPop:)")
    )]
    fn navigation_bar_should_pop(
        &self,
        main: MainThread,
        navigation_bar: UiNavigationBar,
        item: UiNavigationItem,
    ) -> bool {
        let _ = (navigation_bar, item);
        main.never()
    }

    /// `UIKit.UINavigationBarDelegate.navigationBar(_:shouldPush:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "navigationBar(_:shouldPush:)")
    )]
    fn navigation_bar_should_push(
        &self,
        main: MainThread,
        navigation_bar: UiNavigationBar,
        item: UiNavigationItem,
    ) -> bool {
        let _ = (navigation_bar, item);
        main.never()
    }

    /// `UIKit.UINavigationBarDelegate.position(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "position(for:)"))]
    fn position(&self, main: MainThread, bar: AnyUiBarPositioning) -> UiBarPosition {
        let _ = bar;
        main.never()
    }
}

/// `UIKit.UINavigationBar.NSToolbarSection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UINavigationBar.NSToolbarSection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiNavigationBarNsToolbarSection(pub isize);

impl UiNavigationBarNsToolbarSection {
    /// `UIKit.UINavigationBar.NSToolbarSection.none`.
    pub const NONE: UiNavigationBarNsToolbarSection = UiNavigationBarNsToolbarSection(0);

    /// `UIKit.UINavigationBar.NSToolbarSection.sidebar`.
    pub const SIDEBAR: UiNavigationBarNsToolbarSection = UiNavigationBarNsToolbarSection(1);

    /// `UIKit.UINavigationBar.NSToolbarSection.supplementary`.
    pub const SUPPLEMENTARY: UiNavigationBarNsToolbarSection = UiNavigationBarNsToolbarSection(2);

    /// `UIKit.UINavigationBar.NSToolbarSection.content`.
    pub const CONTENT: UiNavigationBarNsToolbarSection = UiNavigationBarNsToolbarSection(3);
}

/// `UIKit.UINavigationController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UINavigationController", main_actor)
)]
pub struct UiNavigationController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiNavigationController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiNavigationController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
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

    /// The value, where `object` is a `UIKit.UINavigationController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiNavigationController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiNavigationController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
