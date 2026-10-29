// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIActivityIndicatorView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIActivityIndicatorView", main_actor)
)]
pub struct UiActivityIndicatorView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiActivityIndicatorView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiActivityIndicatorView {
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

    /// The value, where `object` is a `UIKit.UIActivityIndicatorView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiActivityIndicatorView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiActivityIndicatorView) -> bool {
        let _ = other;
        match self.absent {}
    }
}
