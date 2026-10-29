// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiBarButtonItemStateAppearance {
    /// `UIKit.UIBarButtonItemStateAppearance.titlePositionAdjustment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titlePositionAdjustment"))]
    pub fn title_position_adjustment(&self) -> UiOffset {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItemStateAppearance.titlePositionAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titlePositionAdjustment", set)
    )]
    pub fn set_title_position_adjustment(&self, value: UiOffset) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItemStateAppearance.backgroundImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundImage"))]
    pub fn background_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItemStateAppearance.backgroundImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundImage", set))]
    pub fn set_background_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItemStateAppearance.backgroundImagePositionAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundImagePositionAdjustment")
    )]
    pub fn background_image_position_adjustment(&self) -> UiOffset {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItemStateAppearance.backgroundImagePositionAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundImagePositionAdjustment", set)
    )]
    pub fn set_background_image_position_adjustment(&self, value: UiOffset) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItemStateAppearance.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiBarButtonItemStateAppearance {
        main.never()
    }
}

/// `UIKit.UIBarButtonItem.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIBarButtonItem.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiBarButtonItemStyle(pub isize);

impl UiBarButtonItemStyle {
    /// `UIKit.UIBarButtonItem.Style.plain`.
    pub const PLAIN: UiBarButtonItemStyle = UiBarButtonItemStyle(0);

    /// `UIKit.UIBarButtonItem.Style.prominent`.
    pub const PROMINENT: UiBarButtonItemStyle = UiBarButtonItemStyle(2);
}

/// `UIKit.UIBarButtonItem.SystemItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIBarButtonItem.SystemItem")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiBarButtonItemSystemItem(pub isize);

impl UiBarButtonItemSystemItem {
    /// `UIKit.UIBarButtonItem.SystemItem.done`.
    pub const DONE: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(0);

    /// `UIKit.UIBarButtonItem.SystemItem.cancel`.
    pub const CANCEL: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(1);

    /// `UIKit.UIBarButtonItem.SystemItem.edit`.
    pub const EDIT: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(2);

    /// `UIKit.UIBarButtonItem.SystemItem.save`.
    pub const SAVE: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(3);

    /// `UIKit.UIBarButtonItem.SystemItem.add`.
    pub const ADD: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(4);

    /// `UIKit.UIBarButtonItem.SystemItem.flexibleSpace`.
    pub const FLEXIBLE_SPACE: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(5);

    /// `UIKit.UIBarButtonItem.SystemItem.fixedSpace`.
    pub const FIXED_SPACE: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(6);

    /// `UIKit.UIBarButtonItem.SystemItem.compose`.
    pub const COMPOSE: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(7);

    /// `UIKit.UIBarButtonItem.SystemItem.reply`.
    pub const REPLY: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(8);

    /// `UIKit.UIBarButtonItem.SystemItem.action`.
    pub const ACTION: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(9);

    /// `UIKit.UIBarButtonItem.SystemItem.organize`.
    pub const ORGANIZE: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(10);

    /// `UIKit.UIBarButtonItem.SystemItem.bookmarks`.
    pub const BOOKMARKS: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(11);

    /// `UIKit.UIBarButtonItem.SystemItem.search`.
    pub const SEARCH: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(12);

    /// `UIKit.UIBarButtonItem.SystemItem.refresh`.
    pub const REFRESH: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(13);

    /// `UIKit.UIBarButtonItem.SystemItem.stop`.
    pub const STOP: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(14);

    /// `UIKit.UIBarButtonItem.SystemItem.camera`.
    pub const CAMERA: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(15);

    /// `UIKit.UIBarButtonItem.SystemItem.trash`.
    pub const TRASH: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(16);

    /// `UIKit.UIBarButtonItem.SystemItem.play`.
    pub const PLAY: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(17);

    /// `UIKit.UIBarButtonItem.SystemItem.pause`.
    pub const PAUSE: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(18);

    /// `UIKit.UIBarButtonItem.SystemItem.rewind`.
    pub const REWIND: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(19);

    /// `UIKit.UIBarButtonItem.SystemItem.fastForward`.
    pub const FAST_FORWARD: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(20);

    /// `UIKit.UIBarButtonItem.SystemItem.undo`.
    pub const UNDO: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(21);

    /// `UIKit.UIBarButtonItem.SystemItem.redo`.
    pub const REDO: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(22);

    /// `UIKit.UIBarButtonItem.SystemItem.close`.
    pub const CLOSE: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(24);

    /// `UIKit.UIBarButtonItem.SystemItem.writingTools`.
    pub const WRITING_TOOLS: UiBarButtonItemSystemItem = UiBarButtonItemSystemItem(25);
}

/// `UIKit.UIBarItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIBarItem", main_actor))]
pub struct UiBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiBarItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
