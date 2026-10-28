// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPreviewRepresentingActivityItem {
    /// `AppKit.NSPreviewRepresentingActivityItem.init(item:title:image:icon:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(item:title:image:icon:)"))]
    pub fn with_item_title_image_icon(
        platform: Platform,
        item: &NsObject,
        title: Option<&str>,
        image: Option<&NsImage>,
        icon: Option<&NsImage>,
    ) -> NsPreviewRepresentingActivityItem {
        let _ = (item, title, image, icon);
        platform.never()
    }

    /// `AppKit.NSPreviewRepresentingActivityItem.init(item:title:imageProvider:iconProvider:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(item:title:imageProvider:iconProvider:)")
    )]
    pub fn with_item_title_image_provider_icon_provider(
        platform: Platform,
        item: &NsObject,
        title: Option<&str>,
        image_provider: Option<&NsItemProvider>,
        icon_provider: Option<&NsItemProvider>,
    ) -> NsPreviewRepresentingActivityItem {
        let _ = (item, title, image_provider, icon_provider);
        platform.never()
    }
}

/// `AppKit.NSPrintInfo`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSPrintInfo"))]
pub struct NsPrintInfo {
    pub(crate) absent: Absent,
}

impl Clone for NsPrintInfo {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPrintInfo {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPrintInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPrintInfo> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPrintInfo) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPrintInfo {
    /// `AppKit.NSPrintInfo.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> NsPrintInfo {
        platform.never()
    }

    /// Sets `AppKit.NSPrintInfo.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared", set))]
    pub fn set_shared(platform: Platform, value: &NsPrintInfo) {
        let _ = value;
        platform.never()
    }

    /// `AppKit.NSPrintInfo.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsPrintInfo {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSPrintInfo.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsPrintInfo {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.dictionary()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dictionary()"))]
    pub fn dictionary(&self) -> NsMutableDictionary {
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.paperName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paperName"))]
    pub fn paper_name(&self) -> Option<NsPrinterPaperName> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintInfo.paperName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paperName", set))]
    pub fn set_paper_name(&self, value: Option<&NsPrinterPaperName>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.paperSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paperSize"))]
    pub fn paper_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintInfo.paperSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paperSize", set))]
    pub fn set_paper_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.orientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orientation"))]
    pub fn orientation(&self) -> NsPrintInfoPaperOrientation {
        match self.absent {}
    }
}

impl NsPrintInfo {
    /// Sets `AppKit.NSPrintInfo.orientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orientation", set))]
    pub fn set_orientation(&self, value: NsPrintInfoPaperOrientation) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.scalingFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scalingFactor"))]
    pub fn scaling_factor(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintInfo.scalingFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scalingFactor", set))]
    pub fn set_scaling_factor(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.leftMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftMargin"))]
    pub fn left_margin(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintInfo.leftMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftMargin", set))]
    pub fn set_left_margin(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.rightMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightMargin"))]
    pub fn right_margin(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintInfo.rightMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightMargin", set))]
    pub fn set_right_margin(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.topMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topMargin"))]
    pub fn top_margin(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintInfo.topMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topMargin", set))]
    pub fn set_top_margin(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.bottomMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomMargin"))]
    pub fn bottom_margin(&self) -> f64 {
        match self.absent {}
    }
}
