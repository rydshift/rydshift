// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIApplicationShortcutIcon`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIApplicationShortcutIcon")
)]
pub struct UiApplicationShortcutIcon {
    pub(crate) absent: Absent,
}

impl Clone for UiApplicationShortcutIcon {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiApplicationShortcutIcon {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIApplicationShortcutIcon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiApplicationShortcutIcon> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiApplicationShortcutIcon) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiApplicationShortcutIcon {
    /// `UIKit.UIApplicationShortcutIcon.init(type:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(type:)"))]
    pub fn with_type(
        platform: Platform,
        type_: UiApplicationShortcutIconIconType,
    ) -> UiApplicationShortcutIcon {
        let _ = type_;
        platform.never()
    }

    /// `UIKit.UIApplicationShortcutIcon.init(templateImageName:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(templateImageName:)"))]
    pub fn with_template_image_name(
        platform: Platform,
        template_image_name: &str,
    ) -> UiApplicationShortcutIcon {
        let _ = template_image_name;
        platform.never()
    }

    /// `UIKit.UIApplicationShortcutIcon.init(systemImageName:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(systemImageName:)"))]
    pub fn with_system_image_name(
        platform: Platform,
        system_image_name: &str,
    ) -> UiApplicationShortcutIcon {
        let _ = system_image_name;
        platform.never()
    }

    /// `UIKit.UIApplicationShortcutIcon.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiApplicationShortcutIcon {
        platform.never()
    }
}

/// `UIKit.UIApplicationShortcutIcon.IconType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIApplicationShortcutIcon.IconType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiApplicationShortcutIconIconType(pub isize);

impl UiApplicationShortcutIconIconType {
    /// `UIKit.UIApplicationShortcutIcon.IconType.compose`.
    pub const COMPOSE: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(0);

    /// `UIKit.UIApplicationShortcutIcon.IconType.play`.
    pub const PLAY: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(1);

    /// `UIKit.UIApplicationShortcutIcon.IconType.pause`.
    pub const PAUSE: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(2);

    /// `UIKit.UIApplicationShortcutIcon.IconType.add`.
    pub const ADD: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(3);

    /// `UIKit.UIApplicationShortcutIcon.IconType.location`.
    pub const LOCATION: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(4);

    /// `UIKit.UIApplicationShortcutIcon.IconType.search`.
    pub const SEARCH: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(5);

    /// `UIKit.UIApplicationShortcutIcon.IconType.share`.
    pub const SHARE: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(6);

    /// `UIKit.UIApplicationShortcutIcon.IconType.prohibit`.
    pub const PROHIBIT: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(7);

    /// `UIKit.UIApplicationShortcutIcon.IconType.contact`.
    pub const CONTACT: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(8);

    /// `UIKit.UIApplicationShortcutIcon.IconType.home`.
    pub const HOME: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(9);

    /// `UIKit.UIApplicationShortcutIcon.IconType.markLocation`.
    pub const MARK_LOCATION: UiApplicationShortcutIconIconType =
        UiApplicationShortcutIconIconType(10);

    /// `UIKit.UIApplicationShortcutIcon.IconType.favorite`.
    pub const FAVORITE: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(11);

    /// `UIKit.UIApplicationShortcutIcon.IconType.love`.
    pub const LOVE: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(12);

    /// `UIKit.UIApplicationShortcutIcon.IconType.cloud`.
    pub const CLOUD: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(13);

    /// `UIKit.UIApplicationShortcutIcon.IconType.invitation`.
    pub const INVITATION: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(14);

    /// `UIKit.UIApplicationShortcutIcon.IconType.confirmation`.
    pub const CONFIRMATION: UiApplicationShortcutIconIconType =
        UiApplicationShortcutIconIconType(15);

    /// `UIKit.UIApplicationShortcutIcon.IconType.mail`.
    pub const MAIL: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(16);

    /// `UIKit.UIApplicationShortcutIcon.IconType.message`.
    pub const MESSAGE: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(17);

    /// `UIKit.UIApplicationShortcutIcon.IconType.date`.
    pub const DATE: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(18);

    /// `UIKit.UIApplicationShortcutIcon.IconType.time`.
    pub const TIME: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(19);

    /// `UIKit.UIApplicationShortcutIcon.IconType.capturePhoto`.
    pub const CAPTURE_PHOTO: UiApplicationShortcutIconIconType =
        UiApplicationShortcutIconIconType(20);

    /// `UIKit.UIApplicationShortcutIcon.IconType.captureVideo`.
    pub const CAPTURE_VIDEO: UiApplicationShortcutIconIconType =
        UiApplicationShortcutIconIconType(21);

    /// `UIKit.UIApplicationShortcutIcon.IconType.task`.
    pub const TASK: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(22);

    /// `UIKit.UIApplicationShortcutIcon.IconType.taskCompleted`.
    pub const TASK_COMPLETED: UiApplicationShortcutIconIconType =
        UiApplicationShortcutIconIconType(23);

    /// `UIKit.UIApplicationShortcutIcon.IconType.alarm`.
    pub const ALARM: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(24);

    /// `UIKit.UIApplicationShortcutIcon.IconType.bookmark`.
    pub const BOOKMARK: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(25);

    /// `UIKit.UIApplicationShortcutIcon.IconType.shuffle`.
    pub const SHUFFLE: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(26);

    /// `UIKit.UIApplicationShortcutIcon.IconType.audio`.
    pub const AUDIO: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(27);

    /// `UIKit.UIApplicationShortcutIcon.IconType.update`.
    pub const UPDATE: UiApplicationShortcutIconIconType = UiApplicationShortcutIconIconType(28);
}

/// `UIKit.UIApplicationShortcutItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIApplicationShortcutItem")
)]
pub struct UiApplicationShortcutItem {
    pub(crate) absent: Absent,
}

impl Clone for UiApplicationShortcutItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiApplicationShortcutItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIApplicationShortcutItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiApplicationShortcutItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiApplicationShortcutItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
