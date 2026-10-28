// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSImageView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSImageView", main_actor)
)]
pub struct NsImageView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsImageView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsImageView {
    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSImageView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsImageView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsImageView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsImageView {
    /// `AppKit.NSImageView.init(image:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(image:)"))]
    pub fn with_image(main: MainThread, image: &NsImage) -> NsImageView {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSImageView.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable", set))]
    pub fn set_is_editable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.imageAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageAlignment"))]
    pub fn image_alignment(&self) -> NsImageAlignment {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.imageAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageAlignment", set))]
    pub fn set_image_alignment(&self, value: NsImageAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.imageScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScaling"))]
    pub fn image_scaling(&self) -> NsImageScaling {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.imageScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScaling", set))]
    pub fn set_image_scaling(&self, value: NsImageScaling) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.imageFrameStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageFrameStyle"))]
    pub fn image_frame_style(&self) -> NsImageViewFrameStyle {
        match self.absent {}
    }
}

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
