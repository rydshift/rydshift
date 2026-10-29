// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIMotionEffectGroup`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIMotionEffectGroup", main_actor)
)]
pub struct UiMotionEffectGroup {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiMotionEffectGroup {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiMotionEffectGroup {
    /// The value as a `UIKit.UIMotionEffect`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_motion_effect(&self) -> UiMotionEffect {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIMotionEffectGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiMotionEffectGroup> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiMotionEffectGroup) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiMotionEffectGroup {
    /// `UIKit.UIMotionEffectGroup.motionEffects`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "motionEffects"))]
    pub fn motion_effects(&self) -> Option<Vec<UiMotionEffect>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIMotionEffectGroup.motionEffects`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "motionEffects", set))]
    pub fn set_motion_effects(&self, value: Option<&[&UiMotionEffect]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIMotionEffectGroup.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiMotionEffectGroup {
        main.never()
    }

    /// `UIKit.UIMotionEffectGroup.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiMotionEffectGroup> {
        let _ = coder;
        main.never()
    }
}

/// `UIKit.UIMutableApplicationShortcutItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIMutableApplicationShortcutItem")
)]
pub struct UiMutableApplicationShortcutItem {
    pub(crate) absent: Absent,
}

impl Clone for UiMutableApplicationShortcutItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiMutableApplicationShortcutItem {
    /// The value as a `UIKit.UIApplicationShortcutItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_application_shortcut_item(&self) -> UiApplicationShortcutItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIMutableApplicationShortcutItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiMutableApplicationShortcutItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiMutableApplicationShortcutItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiMutableApplicationShortcutItem {
    /// `UIKit.UIMutableApplicationShortcutItem.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// Sets `UIKit.UIMutableApplicationShortcutItem.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type", set))]
    pub fn set_type(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIMutableApplicationShortcutItem.localizedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedTitle"))]
    pub fn localized_title(&self) -> String {
        match self.absent {}
    }

    /// Sets `UIKit.UIMutableApplicationShortcutItem.localizedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedTitle", set))]
    pub fn set_localized_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIMutableApplicationShortcutItem.localizedSubtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedSubtitle"))]
    pub fn localized_subtitle(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIMutableApplicationShortcutItem.localizedSubtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedSubtitle", set))]
    pub fn set_localized_subtitle(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIMutableApplicationShortcutItem.icon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "icon"))]
    pub fn icon(&self) -> Option<UiApplicationShortcutIcon> {
        match self.absent {}
    }

    /// Sets `UIKit.UIMutableApplicationShortcutItem.icon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "icon", set))]
    pub fn set_icon(&self, value: Option<&UiApplicationShortcutIcon>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIMutableApplicationShortcutItem.init(type:localizedTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(type:localizedTitle:)"))]
    pub fn with_type_localized_title(
        platform: Platform,
        type_: &str,
        localized_title: &str,
    ) -> UiMutableApplicationShortcutItem {
        let _ = (type_, localized_title);
        platform.never()
    }
}

/// `any UIKit.UIMutableTraits`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "UIKit.UIMutableTraits"))]
pub struct AnyUiMutableTraits {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiMutableTraits {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiMutableTraits {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiMutableTraits) -> bool {
        let _ = other;
        match self.absent {}
    }
}
