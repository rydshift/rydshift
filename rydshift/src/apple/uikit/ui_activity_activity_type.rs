// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIActivity.ActivityType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIActivity.ActivityType")
)]
pub struct UiActivityActivityType {
    pub(crate) absent: Absent,
}

impl Clone for UiActivityActivityType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiActivityActivityType {
    /// `UIKit.UIActivity.ActivityType.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> UiActivityActivityType {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiActivityActivityType {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.postToFacebook`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "postToFacebook"))]
    pub fn post_to_facebook(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.postToTwitter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "postToTwitter"))]
    pub fn post_to_twitter(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.postToWeibo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "postToWeibo"))]
    pub fn post_to_weibo(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.message`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "message"))]
    pub fn message(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.mail`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mail"))]
    pub fn mail(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.print`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "print"))]
    pub fn print(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.copyToPasteboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "copyToPasteboard"))]
    pub fn copy_to_pasteboard(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.assignToContact`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "assignToContact"))]
    pub fn assign_to_contact(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }
}

impl UiActivityActivityType {
    /// `UIKit.UIActivity.ActivityType.saveToCameraRoll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "saveToCameraRoll"))]
    pub fn save_to_camera_roll(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.addToReadingList`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "addToReadingList"))]
    pub fn add_to_reading_list(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.postToFlickr`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "postToFlickr"))]
    pub fn post_to_flickr(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.postToVimeo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "postToVimeo"))]
    pub fn post_to_vimeo(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.postToTencentWeibo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "postToTencentWeibo"))]
    pub fn post_to_tencent_weibo(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.airDrop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "airDrop"))]
    pub fn air_drop(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.openInIBooks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "openInIBooks"))]
    pub fn open_in_i_books(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.markupAsPDF`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "markupAsPDF"))]
    pub fn markup_as_pdf(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.sharePlay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sharePlay"))]
    pub fn share_play(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.collaborationInviteWithLink`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "collaborationInviteWithLink")
    )]
    pub fn collaboration_invite_with_link(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }
}

impl UiActivityActivityType {
    /// `UIKit.UIActivity.ActivityType.collaborationCopyLink`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "collaborationCopyLink")
    )]
    pub fn collaboration_copy_link(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }

    /// `UIKit.UIActivity.ActivityType.addToHomeScreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "addToHomeScreen"))]
    pub fn add_to_home_screen(platform: Platform) -> UiActivityActivityType {
        platform.never()
    }
}

/// `UIKit.UIActivity.Category`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIActivity.Category"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiActivityCategory(pub isize);

impl UiActivityCategory {
    /// `UIKit.UIActivity.Category.action`.
    pub const ACTION: UiActivityCategory = UiActivityCategory(0);

    /// `UIKit.UIActivity.Category.share`.
    pub const SHARE: UiActivityCategory = UiActivityCategory(1);
}

/// `UIKit.UIActivityCollaborationMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIActivityCollaborationMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiActivityCollaborationMode(pub isize);

impl UiActivityCollaborationMode {
    /// `UIKit.UIActivityCollaborationMode.sendCopy`.
    pub const SEND_COPY: UiActivityCollaborationMode = UiActivityCollaborationMode(0);

    /// `UIKit.UIActivityCollaborationMode.collaborate`.
    pub const COLLABORATE: UiActivityCollaborationMode = UiActivityCollaborationMode(1);
}
