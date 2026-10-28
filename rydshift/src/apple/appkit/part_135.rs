// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsEventSpecialKey {
    /// `AppKit.NSEvent.SpecialKey.clearDisplay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "clearDisplay"))]
    pub fn clear_display(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.insertLine`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "insertLine"))]
    pub fn insert_line(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.deleteLine`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "deleteLine"))]
    pub fn delete_line(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.insertCharacter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "insertCharacter"))]
    pub fn insert_character(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.deleteCharacter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "deleteCharacter"))]
    pub fn delete_character(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.prev`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "prev"))]
    pub fn prev(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.next`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "next"))]
    pub fn next(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.select`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "select"))]
    pub fn select(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.execute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "execute"))]
    pub fn execute(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.undo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "undo"))]
    pub fn undo(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }
}

impl NsEventSpecialKey {
    /// `AppKit.NSEvent.SpecialKey.redo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "redo"))]
    pub fn redo(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.find`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "find"))]
    pub fn find(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.help`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "help"))]
    pub fn help(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.modeSwitch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "modeSwitch"))]
    pub fn mode_switch(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.enter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "enter"))]
    pub fn enter(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.backspace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "backspace"))]
    pub fn backspace(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.tab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tab"))]
    pub fn tab(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.newline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "newline"))]
    pub fn newline(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.formFeed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "formFeed"))]
    pub fn form_feed(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.carriageReturn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "carriageReturn"))]
    pub fn carriage_return(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }
}

impl NsEventSpecialKey {
    /// `AppKit.NSEvent.SpecialKey.backTab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "backTab"))]
    pub fn back_tab(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.delete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "delete"))]
    pub fn delete(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.lineSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lineSeparator"))]
    pub fn line_separator(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.paragraphSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "paragraphSeparator"))]
    pub fn paragraph_separator(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }
}

/// `AppKit.NSEvent.SwipeTrackingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSEvent.SwipeTrackingOptions")
)]
pub struct NsEventSwipeTrackingOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsEventSwipeTrackingOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsEventSwipeTrackingOptions {
    /// `AppKit.NSEvent.SwipeTrackingOptions.lockDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lockDirection"))]
    pub fn lock_direction(platform: Platform) -> NsEventSwipeTrackingOptions {
        platform.never()
    }

    /// `AppKit.NSEvent.SwipeTrackingOptions.clampGestureAmount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "clampGestureAmount"))]
    pub fn clamp_gesture_amount(platform: Platform) -> NsEventSwipeTrackingOptions {
        platform.never()
    }
}

/// `AppKit.NSFilePromiseProvider`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSFilePromiseProvider"))]
pub struct NsFilePromiseProvider {
    pub(crate) absent: Absent,
}

impl Clone for NsFilePromiseProvider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFilePromiseProvider {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSFilePromiseProvider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFilePromiseProvider> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFilePromiseProvider) -> bool {
        let _ = other;
        match self.absent {}
    }
}
