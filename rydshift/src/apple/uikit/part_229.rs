// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiImageView {
    /// `UIKit.UIImageView.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted"))]
    pub fn is_highlighted(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted", set))]
    pub fn set_is_highlighted(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageView.animationImages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationImages"))]
    pub fn animation_images(&self) -> Option<Vec<UiImage>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.animationImages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationImages", set))]
    pub fn set_animation_images(&self, value: Option<&[&UiImage]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageView.highlightedAnimationImages`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "highlightedAnimationImages")
    )]
    pub fn highlighted_animation_images(&self) -> Option<Vec<UiImage>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.highlightedAnimationImages`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "highlightedAnimationImages", set)
    )]
    pub fn set_highlighted_animation_images(&self, value: Option<&[&UiImage]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageView.animationDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationDuration"))]
    pub fn animation_duration(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.animationDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationDuration", set))]
    pub fn set_animation_duration(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageView.animationRepeatCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationRepeatCount"))]
    pub fn animation_repeat_count(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.animationRepeatCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationRepeatCount", set))]
    pub fn set_animation_repeat_count(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }
}

impl UiImageView {
    /// `UIKit.UIImageView.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageView.startAnimating()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "startAnimating()"))]
    pub fn start_animating(&self) {
        match self.absent {}
    }

    /// `UIKit.UIImageView.stopAnimating()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stopAnimating()"))]
    pub fn stop_animating(&self) {
        match self.absent {}
    }

    /// `UIKit.UIImageView.isAnimating`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAnimating"))]
    pub fn is_animating(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIImageView.preferredImageDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredImageDynamicRange")
    )]
    pub fn preferred_image_dynamic_range(&self) -> UiImageDynamicRange {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.preferredImageDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredImageDynamicRange", set)
    )]
    pub fn set_preferred_image_dynamic_range(&self, value: UiImageDynamicRange) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageView.imageDynamicRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageDynamicRange"))]
    pub fn image_dynamic_range(&self) -> UiImageDynamicRange {
        match self.absent {}
    }

    /// `UIKit.UIImageView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiImageView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIImageView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiImageView> {
        let _ = coder;
        main.never()
    }
}

impl UiImageView {
    /// `UIKit.UIImageView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiImageView {
        main.never()
    }

    /// `UIKit.UIImageView.adjustsImageSizeForAccessibilityContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adjustsImageSizeForAccessibilityContentSizeCategory")
    )]
    pub fn adjusts_image_size_for_accessibility_content_size_category(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.adjustsImageSizeForAccessibilityContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "adjustsImageSizeForAccessibilityContentSizeCategory",
            set
        )
    )]
    pub fn set_adjusts_image_size_for_accessibility_content_size_category(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UIImpactFeedbackGenerator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIImpactFeedbackGenerator", main_actor)
)]
pub struct UiImpactFeedbackGenerator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiImpactFeedbackGenerator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiImpactFeedbackGenerator {
    /// The value as a `UIKit.UIFeedbackGenerator`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_feedback_generator(&self) -> UiFeedbackGenerator {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIImpactFeedbackGenerator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiImpactFeedbackGenerator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiImpactFeedbackGenerator) -> bool {
        let _ = other;
        match self.absent {}
    }
}
