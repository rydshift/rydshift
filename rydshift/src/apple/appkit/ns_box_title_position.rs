// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSBox.TitlePosition`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSBox.TitlePosition"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsBoxTitlePosition(pub usize);

impl NsBoxTitlePosition {
    /// `AppKit.NSBox.TitlePosition.noTitle`.
    pub const NO_TITLE: NsBoxTitlePosition = NsBoxTitlePosition(0);

    /// `AppKit.NSBox.TitlePosition.aboveTop`.
    pub const ABOVE_TOP: NsBoxTitlePosition = NsBoxTitlePosition(1);

    /// `AppKit.NSBox.TitlePosition.atTop`.
    pub const AT_TOP: NsBoxTitlePosition = NsBoxTitlePosition(2);

    /// `AppKit.NSBox.TitlePosition.belowTop`.
    pub const BELOW_TOP: NsBoxTitlePosition = NsBoxTitlePosition(3);

    /// `AppKit.NSBox.TitlePosition.aboveBottom`.
    pub const ABOVE_BOTTOM: NsBoxTitlePosition = NsBoxTitlePosition(4);

    /// `AppKit.NSBox.TitlePosition.atBottom`.
    pub const AT_BOTTOM: NsBoxTitlePosition = NsBoxTitlePosition(5);

    /// `AppKit.NSBox.TitlePosition.belowBottom`.
    pub const BELOW_BOTTOM: NsBoxTitlePosition = NsBoxTitlePosition(6);
}

/// `AppKit.NSBrowser`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSBrowser", main_actor))]
pub struct NsBrowser {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsBrowser {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsBrowser {
    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSBrowser`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsBrowser> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsBrowser) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsBrowser {
    /// `AppKit.NSBrowser.loadColumnZero()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "loadColumnZero()"))]
    pub fn load_column_zero(&self) {
        match self.absent {}
    }

    /// `AppKit.NSBrowser.isLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLoaded"))]
    pub fn is_loaded(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSBrowser.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsBrowserDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsBrowserDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.reusesColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reusesColumns"))]
    pub fn reuses_columns(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.reusesColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reusesColumns", set))]
    pub fn set_reuses_columns(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.hasHorizontalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasHorizontalScroller"))]
    pub fn has_horizontal_scroller(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.hasHorizontalScroller`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hasHorizontalScroller", set)
    )]
    pub fn set_has_horizontal_scroller(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.autohidesScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autohidesScroller"))]
    pub fn autohides_scroller(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.autohidesScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autohidesScroller", set))]
    pub fn set_autohides_scroller(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
