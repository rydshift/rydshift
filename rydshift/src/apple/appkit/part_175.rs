// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsImageView {
    /// Sets `AppKit.NSImageView.imageFrameStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageFrameStyle", set))]
    pub fn set_image_frame_style(&self, value: NsImageViewFrameStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.symbolConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbolConfiguration"))]
    pub fn symbol_configuration(&self) -> Option<NsImageSymbolConfiguration> {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.symbolConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbolConfiguration", set))]
    pub fn set_symbol_configuration(&self, value: Option<&NsImageSymbolConfiguration>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.contentTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentTintColor"))]
    pub fn content_tint_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.contentTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentTintColor", set))]
    pub fn set_content_tint_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.animates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animates"))]
    pub fn animates(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.animates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animates", set))]
    pub fn set_animates(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.allowsCutCopyPaste`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsCutCopyPaste"))]
    pub fn allows_cut_copy_paste(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.allowsCutCopyPaste`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsCutCopyPaste", set))]
    pub fn set_allows_cut_copy_paste(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.defaultPreferredImageDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultPreferredImageDynamicRange")
    )]
    pub fn default_preferred_image_dynamic_range(main: MainThread) -> NsImageDynamicRange {
        main.never()
    }
}

impl NsImageView {
    /// Sets `AppKit.NSImageView.defaultPreferredImageDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultPreferredImageDynamicRange", set)
    )]
    pub fn set_default_preferred_image_dynamic_range(main: MainThread, value: NsImageDynamicRange) {
        let _ = value;
        main.never()
    }

    /// `AppKit.NSImageView.preferredImageDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredImageDynamicRange")
    )]
    pub fn preferred_image_dynamic_range(&self) -> NsImageDynamicRange {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.preferredImageDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredImageDynamicRange", set)
    )]
    pub fn set_preferred_image_dynamic_range(&self, value: NsImageDynamicRange) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.imageDynamicRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageDynamicRange"))]
    pub fn image_dynamic_range(&self) -> NsImageDynamicRange {
        match self.absent {}
    }

    /// `AppKit.NSImageView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsImageView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSImageView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsImageView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSImageView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsImageView {
        main.never()
    }
}

/// `AppKit.NSImageView.FrameStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSImageView.FrameStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsImageViewFrameStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "photo"))]
    Photo,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "grayBezel"))]
    GrayBezel,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "groove"))]
    Groove,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "button"))]
    Button,
}

/// `AppKit.NSLayoutConstraint`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSLayoutConstraint"))]
pub struct NsLayoutConstraint {
    pub(crate) absent: Absent,
}

impl Clone for NsLayoutConstraint {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLayoutConstraint {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSLayoutConstraint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsLayoutConstraint> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsLayoutConstraint) -> bool {
        let _ = other;
        match self.absent {}
    }
}
