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
    rydshift_tool::apple(cases = "UIKit.UIApplicationShortcutIcon.IconType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiApplicationShortcutIconIconType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "compose"))]
    Compose,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "play"))]
    Play,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pause"))]
    Pause,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "add"))]
    Add,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "location"))]
    Location,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "search"))]
    Search,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "share"))]
    Share,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "prohibit"))]
    Prohibit,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "contact"))]
    Contact,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "home"))]
    Home,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "markLocation"))]
    MarkLocation,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "favorite"))]
    Favorite,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "love"))]
    Love,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cloud"))]
    Cloud,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "invitation"))]
    Invitation,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "confirmation"))]
    Confirmation,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "mail"))]
    Mail,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "message"))]
    Message,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "date"))]
    Date,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "time"))]
    Time,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "capturePhoto"))]
    CapturePhoto,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "captureVideo"))]
    CaptureVideo,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "task"))]
    Task,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "taskCompleted"))]
    TaskCompleted,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alarm"))]
    Alarm,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bookmark"))]
    Bookmark,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "shuffle"))]
    Shuffle,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "audio"))]
    Audio,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "update"))]
    Update,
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
}
