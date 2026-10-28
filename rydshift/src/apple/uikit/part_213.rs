// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
