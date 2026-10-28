// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPrinterPickerController {
    /// `UIKit.UIPrinterPickerController.init(initiallySelectedPrinter:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(initiallySelectedPrinter:)")
    )]
    pub fn with_initially_selected_printer(
        main: MainThread,
        printer: Option<&UiPrinter>,
    ) -> UiPrinterPickerController {
        let _ = printer;
        main.never()
    }

    /// `UIKit.UIPrinterPickerController.selectedPrinter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedPrinter"))]
    pub fn selected_printer(&self) -> Option<UiPrinter> {
        match self.absent {}
    }

    /// `UIKit.UIPrinterPickerController.dismiss(animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismiss(animated:)"))]
    pub fn dismiss(&self, animated: bool) {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UIPrinterPickerController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPrinterPickerController {
        main.never()
    }
}

/// `UIKit.UIProgressView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIProgressView", main_actor)
)]
pub struct UiProgressView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiProgressView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiProgressView {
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

    /// The value, where `object` is a `UIKit.UIProgressView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiProgressView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiProgressView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiProgressView {
    /// `UIKit.UIProgressView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiProgressView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIProgressView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiProgressView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIProgressView.init(progressViewStyle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(progressViewStyle:)"))]
    pub fn with_progress_view_style(
        main: MainThread,
        style: UiProgressViewStyle,
    ) -> UiProgressView {
        let _ = style;
        main.never()
    }

    /// `UIKit.UIProgressView.progressViewStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "progressViewStyle"))]
    pub fn progress_view_style(&self) -> UiProgressViewStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UIProgressView.progressViewStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "progressViewStyle", set))]
    pub fn set_progress_view_style(&self, value: UiProgressViewStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIProgressView.progress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "progress"))]
    pub fn progress(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `UIKit.UIProgressView.progress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "progress", set))]
    pub fn set_progress(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIProgressView.progressTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "progressTintColor"))]
    pub fn progress_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIProgressView.progressTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "progressTintColor", set))]
    pub fn set_progress_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIProgressView.trackTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trackTintColor"))]
    pub fn track_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }
}

impl UiProgressView {
    /// Sets `UIKit.UIProgressView.trackTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trackTintColor", set))]
    pub fn set_track_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIProgressView.progressImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "progressImage"))]
    pub fn progress_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIProgressView.progressImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "progressImage", set))]
    pub fn set_progress_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIProgressView.trackImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trackImage"))]
    pub fn track_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIProgressView.trackImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trackImage", set))]
    pub fn set_track_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIProgressView.setProgress(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setProgress(_:animated:)"))]
    pub fn set_progress_animated(&self, progress: f32, animated: bool) {
        let _ = (progress, animated);
        match self.absent {}
    }

    /// `UIKit.UIProgressView.observedProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "observedProgress"))]
    pub fn observed_progress(&self) -> Option<Progress> {
        match self.absent {}
    }

    /// Sets `UIKit.UIProgressView.observedProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "observedProgress", set))]
    pub fn set_observed_progress(&self, value: Option<&Progress>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIProgressView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiProgressView {
        main.never()
    }
}
