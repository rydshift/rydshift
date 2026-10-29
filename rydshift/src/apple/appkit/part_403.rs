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

    /// `AppKit.NSSplitViewItem.animator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animator()"))]
    pub fn animator(&self) -> NsSplitViewItem {
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSSplitViewItem.Behavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSSplitViewItem.Behavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSplitViewItemBehavior(pub isize);

impl NsSplitViewItemBehavior {
    /// `AppKit.NSSplitViewItem.Behavior.default`.
    pub const DEFAULT: NsSplitViewItemBehavior = NsSplitViewItemBehavior(0);

    /// `AppKit.NSSplitViewItem.Behavior.sidebar`.
    pub const SIDEBAR: NsSplitViewItemBehavior = NsSplitViewItemBehavior(1);

    /// `AppKit.NSSplitViewItem.Behavior.contentList`.
    pub const CONTENT_LIST: NsSplitViewItemBehavior = NsSplitViewItemBehavior(2);

    /// `AppKit.NSSplitViewItem.Behavior.inspector`.
    pub const INSPECTOR: NsSplitViewItemBehavior = NsSplitViewItemBehavior(3);
}

/// `AppKit.NSSplitViewItem.CollapseBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSSplitViewItem.CollapseBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSplitViewItemCollapseBehavior(pub isize);

impl NsSplitViewItemCollapseBehavior {
    /// `AppKit.NSSplitViewItem.CollapseBehavior.default`.
    pub const DEFAULT: NsSplitViewItemCollapseBehavior = NsSplitViewItemCollapseBehavior(0);

    /// `AppKit.NSSplitViewItem.CollapseBehavior.preferResizingSplitViewWithFixedSiblings`.
    pub const PREFER_RESIZING_SPLIT_VIEW_WITH_FIXED_SIBLINGS: NsSplitViewItemCollapseBehavior =
        NsSplitViewItemCollapseBehavior(1);

    /// `AppKit.NSSplitViewItem.CollapseBehavior.preferResizingSiblingsWithFixedSplitView`.
    pub const PREFER_RESIZING_SIBLINGS_WITH_FIXED_SPLIT_VIEW: NsSplitViewItemCollapseBehavior =
        NsSplitViewItemCollapseBehavior(2);

    /// `AppKit.NSSplitViewItem.CollapseBehavior.useConstraints`.
    pub const USE_CONSTRAINTS: NsSplitViewItemCollapseBehavior = NsSplitViewItemCollapseBehavior(3);
}

/// `any AppKit.NSSpringLoadingDestination`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSSpringLoadingDestination")
)]
pub struct AnyNsSpringLoadingDestination {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsSpringLoadingDestination {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsSpringLoadingDestination {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsSpringLoadingDestination) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsSpringLoadingDestination {
    /// An object that conforms to `AppKit.NSSpringLoadingDestination` by `value`'s impl of `NsSpringLoadingDestination`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsSpringLoadingDestination>(
        main: MainThread,
        value: T,
    ) -> AnyNsSpringLoadingDestination {
        let _ = value;
        main.never()
    }
}
