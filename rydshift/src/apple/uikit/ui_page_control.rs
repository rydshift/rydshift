// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPageControl`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPageControl", main_actor)
)]
pub struct UiPageControl {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPageControl {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPageControl {
    /// The value as a `UIKit.UIControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_control(&self) -> UiControl {
        match self.absent {}
    }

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

    /// The value, where `object` is a `UIKit.UIPageControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPageControl> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPageControl) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPageControl {
    /// `UIKit.UIPageControl.numberOfPages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfPages"))]
    pub fn number_of_pages(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageControl.numberOfPages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfPages", set))]
    pub fn set_number_of_pages(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPageControl.currentPage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentPage"))]
    pub fn current_page(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageControl.currentPage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentPage", set))]
    pub fn set_current_page(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPageControl.hidesForSinglePage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hidesForSinglePage"))]
    pub fn hides_for_single_page(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageControl.hidesForSinglePage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hidesForSinglePage", set))]
    pub fn set_hides_for_single_page(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPageControl.progress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "progress"))]
    pub fn progress(&self) -> Option<UiPageControlProgress> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageControl.progress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "progress", set))]
    pub fn set_progress(&self, value: Option<&UiPageControlProgress>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPageControl.pageIndicatorTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pageIndicatorTintColor"))]
    pub fn page_indicator_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageControl.pageIndicatorTintColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "pageIndicatorTintColor", set)
    )]
    pub fn set_page_indicator_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiPageControl {
    /// `UIKit.UIPageControl.currentPageIndicatorTintColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "currentPageIndicatorTintColor")
    )]
    pub fn current_page_indicator_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageControl.currentPageIndicatorTintColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "currentPageIndicatorTintColor", set)
    )]
    pub fn set_current_page_indicator_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPageControl.backgroundStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundStyle"))]
    pub fn background_style(&self) -> UiPageControlBackgroundStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageControl.backgroundStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundStyle", set))]
    pub fn set_background_style(&self, value: UiPageControlBackgroundStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPageControl.direction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "direction"))]
    pub fn direction(&self) -> UiPageControlDirection {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageControl.direction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "direction", set))]
    pub fn set_direction(&self, value: UiPageControlDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPageControl.interactionState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interactionState"))]
    pub fn interaction_state(&self) -> UiPageControlInteractionState {
        match self.absent {}
    }

    /// `UIKit.UIPageControl.allowsContinuousInteraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsContinuousInteraction")
    )]
    pub fn allows_continuous_interaction(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageControl.allowsContinuousInteraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsContinuousInteraction", set)
    )]
    pub fn set_allows_continuous_interaction(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPageControl.preferredIndicatorImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredIndicatorImage"))]
    pub fn preferred_indicator_image(&self) -> Option<UiImage> {
        match self.absent {}
    }
}
