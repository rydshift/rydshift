// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
