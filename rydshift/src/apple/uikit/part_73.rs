// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiApplicationShortcutItem {
    /// `UIKit.UIApplicationShortcutItem.init(type:localizedTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(type:localizedTitle:)"))]
    pub fn with_type_localized_title(
        platform: Platform,
        type_: &str,
        localized_title: &str,
    ) -> UiApplicationShortcutItem {
        let _ = (type_, localized_title);
        platform.never()
    }

    /// `UIKit.UIApplicationShortcutItem.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIApplicationShortcutItem.localizedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedTitle"))]
    pub fn localized_title(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIApplicationShortcutItem.localizedSubtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedSubtitle"))]
    pub fn localized_subtitle(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIApplicationShortcutItem.icon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "icon"))]
    pub fn icon(&self) -> Option<UiApplicationShortcutIcon> {
        match self.absent {}
    }

    /// `UIKit.UIApplicationShortcutItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiApplicationShortcutItem {
        platform.never()
    }
}

/// `UIKit.UIApplication.State`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIApplication.State"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiApplicationState(pub isize);

impl UiApplicationState {
    /// `UIKit.UIApplication.State.active`.
    pub const ACTIVE: UiApplicationState = UiApplicationState(0);

    /// `UIKit.UIApplication.State.inactive`.
    pub const INACTIVE: UiApplicationState = UiApplicationState(1);

    /// `UIKit.UIApplication.State.background`.
    pub const BACKGROUND: UiApplicationState = UiApplicationState(2);
}

/// `UIKit.UIAttachmentBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIAttachmentBehavior", main_actor)
)]
pub struct UiAttachmentBehavior {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiAttachmentBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiAttachmentBehavior {
    /// The value as a `UIKit.UIDynamicBehavior`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_dynamic_behavior(&self) -> UiDynamicBehavior {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIAttachmentBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiAttachmentBehavior> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiAttachmentBehavior) -> bool {
        let _ = other;
        match self.absent {}
    }
}
