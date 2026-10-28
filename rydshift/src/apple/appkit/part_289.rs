// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSplitViewItem {
    /// Sets `AppKit.NSSplitViewItem.titlebarSeparatorStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titlebarSeparatorStyle", set)
    )]
    pub fn set_titlebar_separator_style(&self, value: NsTitlebarSeparatorStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.automaticallyAdjustsSafeAreaInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "automaticallyAdjustsSafeAreaInsets",
            available = "macOS 26.0"
        )
    )]
    pub fn automatically_adjusts_safe_area_insets(&self, since: SinceMacos26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitViewItem.automaticallyAdjustsSafeAreaInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "automaticallyAdjustsSafeAreaInsets",
            set,
            available = "macOS 26.0"
        )
    )]
    pub fn set_automatically_adjusts_safe_area_insets(&self, since: SinceMacos26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.removeTopAlignedAccessoryViewController(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "removeTopAlignedAccessoryViewController(at:)",
            available = "macOS 26.0"
        )
    )]
    pub fn remove_top_aligned_accessory_view_controller(
        &self,
        since: SinceMacos26_0,
        index: isize,
    ) {
        let _ = (since, index);
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.removeBottomAlignedAccessoryViewController(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "removeBottomAlignedAccessoryViewController(at:)",
            available = "macOS 26.0"
        )
    )]
    pub fn remove_bottom_aligned_accessory_view_controller(
        &self,
        since: SinceMacos26_0,
        index: isize,
    ) {
        let _ = (since, index);
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsSplitViewItem> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSSplitViewItem.unspecifiedDimension`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "unspecifiedDimension")
    )]
    pub fn unspecified_dimension(platform: Platform) -> f64 {
        platform.never()
    }

    /// `AppKit.NSSplitViewItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsSplitViewItem {
        platform.never()
    }
}

/// `AppKit.NSSplitViewItem.Behavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSSplitViewItem.Behavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsSplitViewItemBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sidebar"))]
    Sidebar,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "contentList"))]
    ContentList,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inspector"))]
    Inspector,
}

/// `AppKit.NSSplitViewItem.CollapseBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSSplitViewItem.CollapseBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsSplitViewItemCollapseBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "preferResizingSplitViewWithFixedSiblings")
    )]
    PreferResizingSplitViewWithFixedSiblings,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "preferResizingSiblingsWithFixedSplitView")
    )]
    PreferResizingSiblingsWithFixedSplitView,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "useConstraints"))]
    UseConstraints,
}

/// `AppKit.NSSpringLoadingHighlight`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSSpringLoadingHighlight")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsSpringLoadingHighlight {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "standard"))]
    Standard,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "emphasized"))]
    Emphasized,
}

/// `AppKit.NSSpringLoadingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSSpringLoadingOptions")
)]
pub struct NsSpringLoadingOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsSpringLoadingOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSpringLoadingOptions {
    /// `AppKit.NSSpringLoadingOptions.disabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disabled"))]
    pub fn disabled(platform: Platform) -> NsSpringLoadingOptions {
        platform.never()
    }

    /// `AppKit.NSSpringLoadingOptions.enabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "enabled"))]
    pub fn enabled(platform: Platform) -> NsSpringLoadingOptions {
        platform.never()
    }

    /// `AppKit.NSSpringLoadingOptions.continuousActivation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "continuousActivation")
    )]
    pub fn continuous_activation(platform: Platform) -> NsSpringLoadingOptions {
        platform.never()
    }

    /// `AppKit.NSSpringLoadingOptions.noHover`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "noHover"))]
    pub fn no_hover(platform: Platform) -> NsSpringLoadingOptions {
        platform.never()
    }
}

/// `AppKit.NSStackView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSStackView", main_actor)
)]
pub struct NsStackView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsStackView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsStackView {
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

    /// The value, where `object` is a `AppKit.NSStackView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsStackView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsStackView) -> bool {
        let _ = other;
        match self.absent {}
    }
}
