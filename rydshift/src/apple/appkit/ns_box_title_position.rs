// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSBox.TitlePosition`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSBox.TitlePosition"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsBoxTitlePosition {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "noTitle"))]
    NoTitle,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "aboveTop"))]
    AboveTop,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "atTop"))]
    AtTop,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "belowTop"))]
    BelowTop,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "aboveBottom"))]
    AboveBottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "atBottom"))]
    AtBottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "belowBottom"))]
    BelowBottom,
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

    /// `AppKit.NSBrowser.separatesColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatesColumns"))]
    pub fn separates_columns(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.separatesColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatesColumns", set))]
    pub fn set_separates_columns(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsBrowser {
    /// `AppKit.NSBrowser.isTitled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTitled"))]
    pub fn is_titled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.isTitled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTitled", set))]
    pub fn set_is_titled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.minColumnWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minColumnWidth"))]
    pub fn min_column_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.minColumnWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minColumnWidth", set))]
    pub fn set_min_column_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.maxVisibleColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxVisibleColumns"))]
    pub fn max_visible_columns(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.maxVisibleColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxVisibleColumns", set))]
    pub fn set_max_visible_columns(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.allowsMultipleSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsMultipleSelection"))]
    pub fn allows_multiple_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.allowsMultipleSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsMultipleSelection", set)
    )]
    pub fn set_allows_multiple_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.allowsBranchSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsBranchSelection"))]
    pub fn allows_branch_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.allowsBranchSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsBranchSelection", set)
    )]
    pub fn set_allows_branch_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
