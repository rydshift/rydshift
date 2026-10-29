// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSlider {
    /// `UIKit.UISlider.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous"))]
    pub fn is_continuous(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISlider.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous", set))]
    pub fn set_is_continuous(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISlider.minimumTrackTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumTrackTintColor"))]
    pub fn minimum_track_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UISlider.minimumTrackTintColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumTrackTintColor", set)
    )]
    pub fn set_minimum_track_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISlider.maximumTrackTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumTrackTintColor"))]
    pub fn maximum_track_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UISlider.maximumTrackTintColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumTrackTintColor", set)
    )]
    pub fn set_maximum_track_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISlider.thumbTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "thumbTintColor"))]
    pub fn thumb_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UISlider.thumbTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "thumbTintColor", set))]
    pub fn set_thumb_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISlider.setValue(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setValue(_:animated:)"))]
    pub fn set_value_animated(&self, value: f32, animated: bool) {
        let _ = (value, animated);
        match self.absent {}
    }

    /// `UIKit.UISlider.setThumbImage(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setThumbImage(_:for:)"))]
    pub fn set_thumb_image(&self, image: Option<&UiImage>, state: UiControlState) {
        let _ = (image, state);
        match self.absent {}
    }
}

impl UiSlider {
    /// `UIKit.UISlider.setMinimumTrackImage(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setMinimumTrackImage(_:for:)")
    )]
    pub fn set_minimum_track_image(&self, image: Option<&UiImage>, state: UiControlState) {
        let _ = (image, state);
        match self.absent {}
    }

    /// `UIKit.UISlider.setMaximumTrackImage(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setMaximumTrackImage(_:for:)")
    )]
    pub fn set_maximum_track_image(&self, image: Option<&UiImage>, state: UiControlState) {
        let _ = (image, state);
        match self.absent {}
    }

    /// `UIKit.UISlider.thumbImage(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "thumbImage(for:)"))]
    pub fn thumb_image(&self, state: UiControlState) -> Option<UiImage> {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UISlider.minimumTrackImage(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "minimumTrackImage(for:)"))]
    pub fn minimum_track_image(&self, state: UiControlState) -> Option<UiImage> {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UISlider.maximumTrackImage(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "maximumTrackImage(for:)"))]
    pub fn maximum_track_image(&self, state: UiControlState) -> Option<UiImage> {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UISlider.currentThumbImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentThumbImage"))]
    pub fn current_thumb_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// `UIKit.UISlider.currentMinimumTrackImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentMinimumTrackImage"))]
    pub fn current_minimum_track_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// `UIKit.UISlider.currentMaximumTrackImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentMaximumTrackImage"))]
    pub fn current_maximum_track_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// `UIKit.UISlider.minimumValueImageRect(forBounds:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "minimumValueImageRect(forBounds:)")
    )]
    pub fn minimum_value_image_rect(&self, bounds: CgRect) -> CgRect {
        let _ = bounds;
        match self.absent {}
    }

    /// `UIKit.UISlider.maximumValueImageRect(forBounds:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "maximumValueImageRect(forBounds:)")
    )]
    pub fn maximum_value_image_rect(&self, bounds: CgRect) -> CgRect {
        let _ = bounds;
        match self.absent {}
    }
}

impl UiSlider {
    /// `UIKit.UISlider.trackRect(forBounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "trackRect(forBounds:)"))]
    pub fn track_rect(&self, bounds: CgRect) -> CgRect {
        let _ = bounds;
        match self.absent {}
    }

    /// `UIKit.UISlider.thumbRect(forBounds:trackRect:value:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "thumbRect(forBounds:trackRect:value:)")
    )]
    pub fn thumb_rect(&self, bounds: CgRect, rect: CgRect, value: f32) -> CgRect {
        let _ = (bounds, rect, value);
        match self.absent {}
    }

    /// `UIKit.UISlider.behavioralStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "behavioralStyle"))]
    pub fn behavioral_style(&self) -> UiBehavioralStyle {
        match self.absent {}
    }

    /// `UIKit.UISlider.preferredBehavioralStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredBehavioralStyle"))]
    pub fn preferred_behavioral_style(&self) -> UiBehavioralStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UISlider.preferredBehavioralStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredBehavioralStyle", set)
    )]
    pub fn set_preferred_behavioral_style(&self, value: UiBehavioralStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISlider.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiSlider {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UISlider.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiSlider> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UISlider.init(frame:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:primaryAction:)"))]
    pub fn with_frame_primary_action(
        main: MainThread,
        frame: CgRect,
        primary_action: Option<&UiAction>,
    ) -> UiSlider {
        let _ = (frame, primary_action);
        main.never()
    }

    /// `UIKit.UISlider.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSlider {
        main.never()
    }
}
