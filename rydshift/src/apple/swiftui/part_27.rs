// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DisplayProxy {
    /// `SwiftUI.DisplayProxy.bounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "bounds", available = "macOS 15.0")
    )]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `SwiftUI.DisplayProxy.safeAreaInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "safeAreaInsets", available = "macOS 15.0")
    )]
    pub fn safe_area_insets(&self) -> EdgeInsets {
        match self.absent {}
    }

    /// `SwiftUI.DisplayProxy.visibleRect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "visibleRect", available = "macOS 15.0")
    )]
    pub fn visible_rect(&self) -> CgRect {
        match self.absent {}
    }
}

/// `SwiftUI.Divider`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Divider"))]
pub struct Divider {
    pub(crate) absent: Absent,
}

impl Clone for Divider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Divider {
    /// `SwiftUI.Divider.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Divider {
        platform.never()
    }
}

/// `SwiftUI.DocumentConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DocumentConfiguration")
)]
pub struct DocumentConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for DocumentConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DocumentConfiguration {
    /// `SwiftUI.DocumentConfiguration.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.DocumentConfiguration.fileURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileURL"))]
    pub fn file_url(&self) -> Option<Url> {
        match self.absent {}
    }
}

/// `SwiftUI.DocumentLaunchGeometryProxy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.DocumentLaunchGeometryProxy",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct DocumentLaunchGeometryProxy {
    pub(crate) absent: Absent,
}

impl Clone for DocumentLaunchGeometryProxy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DocumentLaunchGeometryProxy {
    /// `SwiftUI.DocumentLaunchGeometryProxy.frame`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "frame", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn frame(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `SwiftUI.DocumentLaunchGeometryProxy.frame`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "frame", set, available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn set_frame(&mut self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.DocumentLaunchGeometryProxy.titleViewFrame`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "titleViewFrame",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn title_view_frame(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `SwiftUI.DocumentLaunchGeometryProxy.titleViewFrame`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "titleViewFrame",
            set,
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn set_title_view_frame(&mut self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.DragGesture`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.DragGesture"))]
pub struct DragGesture {
    pub(crate) absent: Absent,
}

impl Clone for DragGesture {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DragGesture {
    /// `SwiftUI.DragGesture.minimumDistance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumDistance"))]
    pub fn minimum_distance(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.DragGesture.minimumDistance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumDistance", set))]
    pub fn set_minimum_distance(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.DragGesture.Value`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DragGesture.Value")
)]
pub struct DragGestureValue {
    pub(crate) absent: Absent,
}

impl Clone for DragGestureValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
