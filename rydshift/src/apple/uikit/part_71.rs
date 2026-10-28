// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiBarButtonItem {
    /// `UIKit.UIBarButtonItem.setBackgroundVerticalPositionAdjustment(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBackgroundVerticalPositionAdjustment(_:for:)")
    )]
    pub fn set_background_vertical_position_adjustment(
        &self,
        adjustment: f64,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (adjustment, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.backgroundVerticalPositionAdjustment(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "backgroundVerticalPositionAdjustment(for:)")
    )]
    pub fn background_vertical_position_adjustment(&self, bar_metrics: UiBarMetrics) -> f64 {
        let _ = bar_metrics;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.setTitlePositionAdjustment(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setTitlePositionAdjustment(_:for:)")
    )]
    pub fn set_title_position_adjustment(&self, adjustment: &UiOffset, bar_metrics: UiBarMetrics) {
        let _ = (adjustment, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.titlePositionAdjustment(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "titlePositionAdjustment(for:)")
    )]
    pub fn title_position_adjustment(&self, bar_metrics: UiBarMetrics) -> UiOffset {
        let _ = bar_metrics;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.setBackButtonBackgroundImage(_:for:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBackButtonBackgroundImage(_:for:barMetrics:)")
    )]
    pub fn set_back_button_background_image(
        &self,
        background_image: Option<&UiImage>,
        state: &UiControlState,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (background_image, state, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.backButtonBackgroundImage(for:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "backButtonBackgroundImage(for:barMetrics:)")
    )]
    pub fn back_button_background_image(
        &self,
        state: &UiControlState,
        bar_metrics: UiBarMetrics,
    ) -> Option<UiImage> {
        let _ = (state, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.setBackButtonTitlePositionAdjustment(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBackButtonTitlePositionAdjustment(_:for:)")
    )]
    pub fn set_back_button_title_position_adjustment(
        &self,
        adjustment: &UiOffset,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (adjustment, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.backButtonTitlePositionAdjustment(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "backButtonTitlePositionAdjustment(for:)")
    )]
    pub fn back_button_title_position_adjustment(&self, bar_metrics: UiBarMetrics) -> UiOffset {
        let _ = bar_metrics;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.setBackButtonBackgroundVerticalPositionAdjustment(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBackButtonBackgroundVerticalPositionAdjustment(_:for:)")
    )]
    pub fn set_back_button_background_vertical_position_adjustment(
        &self,
        adjustment: f64,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (adjustment, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.backButtonBackgroundVerticalPositionAdjustment(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "backButtonBackgroundVerticalPositionAdjustment(for:)")
    )]
    pub fn back_button_background_vertical_position_adjustment(
        &self,
        bar_metrics: UiBarMetrics,
    ) -> f64 {
        let _ = bar_metrics;
        match self.absent {}
    }
}

impl UiBarButtonItem {
    /// `UIKit.UIBarButtonItem.buttonGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonGroup"))]
    pub fn button_group(&self) -> Option<UiBarButtonItemGroup> {
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.frame(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "frame(in:)"))]
    pub fn frame(&self, reference_view: &UiView) -> Option<CgRect> {
        let _ = reference_view;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded"))]
    pub fn is_spring_loaded(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded", set))]
    pub fn set_is_spring_loaded(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UIBarButtonItemAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIBarButtonItemAppearance", main_actor)
)]
pub struct UiBarButtonItemAppearance {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiBarButtonItemAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiBarButtonItemAppearance {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIBarButtonItemAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiBarButtonItemAppearance> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiBarButtonItemAppearance) -> bool {
        let _ = other;
        match self.absent {}
    }
}
