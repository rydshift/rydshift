// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiView {
    /// Sets `UIKit.UIView.clipsToBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clipsToBounds", set))]
    pub fn set_clips_to_bounds(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.alpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alpha"))]
    pub fn alpha(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.alpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alpha", set))]
    pub fn set_alpha(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.isOpaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOpaque"))]
    pub fn is_opaque(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.isOpaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOpaque", set))]
    pub fn set_is_opaque(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.clearsContextBeforeDrawing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "clearsContextBeforeDrawing")
    )]
    pub fn clears_context_before_drawing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.clearsContextBeforeDrawing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "clearsContextBeforeDrawing", set)
    )]
    pub fn set_clears_context_before_drawing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }
}

impl UiView {
    /// Sets `UIKit.UIView.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.contentMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentMode"))]
    pub fn content_mode(&self) -> UiViewContentMode {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.contentMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentMode", set))]
    pub fn set_content_mode(&self, value: UiViewContentMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.mask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mask"))]
    pub fn mask(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.mask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mask", set))]
    pub fn set_mask(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.tintAdjustmentMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintAdjustmentMode"))]
    pub fn tint_adjustment_mode(&self) -> UiViewTintAdjustmentMode {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.tintAdjustmentMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintAdjustmentMode", set))]
    pub fn set_tint_adjustment_mode(&self, value: UiViewTintAdjustmentMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.tintColorDidChange()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tintColorDidChange()"))]
    pub fn tint_color_did_change(&self) {
        match self.absent {}
    }
}
