// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPageControl {
    /// Sets `UIKit.UIPageControl.preferredIndicatorImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredIndicatorImage", set)
    )]
    pub fn set_preferred_indicator_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPageControl.indicatorImage(forPage:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indicatorImage(forPage:)"))]
    pub fn indicator_image(&self, page: isize) -> Option<UiImage> {
        let _ = page;
        match self.absent {}
    }

    /// `UIKit.UIPageControl.setIndicatorImage(_:forPage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setIndicatorImage(_:forPage:)")
    )]
    pub fn set_indicator_image(&self, image: Option<&UiImage>, page: isize) {
        let _ = (image, page);
        match self.absent {}
    }

    /// `UIKit.UIPageControl.preferredCurrentPageIndicatorImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredCurrentPageIndicatorImage")
    )]
    pub fn preferred_current_page_indicator_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageControl.preferredCurrentPageIndicatorImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredCurrentPageIndicatorImage", set)
    )]
    pub fn set_preferred_current_page_indicator_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPageControl.currentPageIndicatorImage(forPage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "currentPageIndicatorImage(forPage:)")
    )]
    pub fn current_page_indicator_image(&self, page: isize) -> Option<UiImage> {
        let _ = page;
        match self.absent {}
    }

    /// `UIKit.UIPageControl.setCurrentPageIndicatorImage(_:forPage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setCurrentPageIndicatorImage(_:forPage:)")
    )]
    pub fn set_current_page_indicator_image(&self, image: Option<&UiImage>, page: isize) {
        let _ = (image, page);
        match self.absent {}
    }

    /// `UIKit.UIPageControl.size(forNumberOfPages:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "size(forNumberOfPages:)"))]
    pub fn size(&self, page_count: isize) -> CgSize {
        let _ = page_count;
        match self.absent {}
    }

    /// `UIKit.UIPageControl.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiPageControl {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIPageControl.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiPageControl> {
        let _ = coder;
        main.never()
    }
}

impl UiPageControl {
    /// `UIKit.UIPageControl.init(frame:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:primaryAction:)"))]
    pub fn with_frame_primary_action(
        main: MainThread,
        frame: CgRect,
        primary_action: Option<&UiAction>,
    ) -> UiPageControl {
        let _ = (frame, primary_action);
        main.never()
    }

    /// `UIKit.UIPageControl.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPageControl {
        main.never()
    }
}

/// `UIKit.UIPageControl.BackgroundStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIPageControl.BackgroundStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPageControlBackgroundStyle(pub isize);

impl UiPageControlBackgroundStyle {
    /// `UIKit.UIPageControl.BackgroundStyle.automatic`.
    pub const AUTOMATIC: UiPageControlBackgroundStyle = UiPageControlBackgroundStyle(0);

    /// `UIKit.UIPageControl.BackgroundStyle.prominent`.
    pub const PROMINENT: UiPageControlBackgroundStyle = UiPageControlBackgroundStyle(1);

    /// `UIKit.UIPageControl.BackgroundStyle.minimal`.
    pub const MINIMAL: UiPageControlBackgroundStyle = UiPageControlBackgroundStyle(2);
}

/// `UIKit.UIPageControl.Direction`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIPageControl.Direction"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPageControlDirection(pub isize);

impl UiPageControlDirection {
    /// `UIKit.UIPageControl.Direction.natural`.
    pub const NATURAL: UiPageControlDirection = UiPageControlDirection(0);

    /// `UIKit.UIPageControl.Direction.leftToRight`.
    pub const LEFT_TO_RIGHT: UiPageControlDirection = UiPageControlDirection(1);

    /// `UIKit.UIPageControl.Direction.rightToLeft`.
    pub const RIGHT_TO_LEFT: UiPageControlDirection = UiPageControlDirection(2);

    /// `UIKit.UIPageControl.Direction.topToBottom`.
    pub const TOP_TO_BOTTOM: UiPageControlDirection = UiPageControlDirection(3);

    /// `UIKit.UIPageControl.Direction.bottomToTop`.
    pub const BOTTOM_TO_TOP: UiPageControlDirection = UiPageControlDirection(4);
}

/// `UIKit.UIPageControl.InteractionState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIPageControl.InteractionState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPageControlInteractionState(pub isize);

impl UiPageControlInteractionState {
    /// `UIKit.UIPageControl.InteractionState.none`.
    pub const NONE: UiPageControlInteractionState = UiPageControlInteractionState(0);

    /// `UIKit.UIPageControl.InteractionState.discrete`.
    pub const DISCRETE: UiPageControlInteractionState = UiPageControlInteractionState(1);

    /// `UIKit.UIPageControl.InteractionState.continuous`.
    pub const CONTINUOUS: UiPageControlInteractionState = UiPageControlInteractionState(2);
}

/// `UIKit.UIPageControlProgress`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIPageControlProgress"))]
pub struct UiPageControlProgress {
    pub(crate) absent: Absent,
}

impl Clone for UiPageControlProgress {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPageControlProgress {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPageControlProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPageControlProgress> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPageControlProgress) -> bool {
        let _ = other;
        match self.absent {}
    }
}
