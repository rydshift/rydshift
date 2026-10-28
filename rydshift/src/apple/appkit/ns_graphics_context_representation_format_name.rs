// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSGraphicsContext.RepresentationFormatName`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSGraphicsContext.RepresentationFormatName")
)]
pub struct NsGraphicsContextRepresentationFormatName {
    pub(crate) absent: Absent,
}

impl Clone for NsGraphicsContextRepresentationFormatName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsGraphicsContextRepresentationFormatName {
    /// `AppKit.NSGraphicsContext.RepresentationFormatName.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsGraphicsContextRepresentationFormatName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSGraphicsContext.RepresentationFormatName.postScript`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "postScript"))]
    pub fn post_script(platform: Platform) -> NsGraphicsContextRepresentationFormatName {
        platform.never()
    }

    /// `AppKit.NSGraphicsContext.RepresentationFormatName.pdf`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pdf"))]
    pub fn pdf(platform: Platform) -> NsGraphicsContextRepresentationFormatName {
        platform.never()
    }
}

/// `AppKit.NSGridCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSGridCell", main_actor)
)]
pub struct NsGridCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsGridCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsGridCell {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSGridCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsGridCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsGridCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsGridCell {
    /// `AppKit.NSGridCell.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView"))]
    pub fn content_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridCell.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView", set))]
    pub fn set_content_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridCell.emptyContentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "emptyContentView"))]
    pub fn empty_content_view(main: MainThread) -> NsView {
        main.never()
    }

    /// `AppKit.NSGridCell.row`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "row"))]
    pub fn row(&self) -> Option<NsGridRow> {
        match self.absent {}
    }

    /// `AppKit.NSGridCell.column`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "column"))]
    pub fn column(&self) -> Option<NsGridColumn> {
        match self.absent {}
    }

    /// `AppKit.NSGridCell.xPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "xPlacement"))]
    pub fn x_placement(&self) -> NsGridCellPlacement {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridCell.xPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "xPlacement", set))]
    pub fn set_x_placement(&self, value: NsGridCellPlacement) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridCell.yPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "yPlacement"))]
    pub fn y_placement(&self) -> NsGridCellPlacement {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridCell.yPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "yPlacement", set))]
    pub fn set_y_placement(&self, value: NsGridCellPlacement) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridCell.rowAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowAlignment"))]
    pub fn row_alignment(&self) -> NsGridRowAlignment {
        match self.absent {}
    }
}

impl NsGridCell {
    /// Sets `AppKit.NSGridCell.rowAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowAlignment", set))]
    pub fn set_row_alignment(&self, value: NsGridRowAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridCell.customPlacementConstraints`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "customPlacementConstraints")
    )]
    pub fn custom_placement_constraints(&self) -> Vec<NsLayoutConstraint> {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridCell.customPlacementConstraints`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "customPlacementConstraints", set)
    )]
    pub fn set_custom_placement_constraints(&self, value: &[&NsLayoutConstraint]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsGridCell> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSGridCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsGridCell {
        main.never()
    }

    /// `AppKit.NSGridCell.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSGridCell.Placement`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSGridCell.Placement"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGridCellPlacement(pub isize);

impl NsGridCellPlacement {
    /// `AppKit.NSGridCell.Placement.inherited`.
    pub const INHERITED: NsGridCellPlacement = NsGridCellPlacement(0);

    /// `AppKit.NSGridCell.Placement.none`.
    pub const NONE: NsGridCellPlacement = NsGridCellPlacement(1);

    /// `AppKit.NSGridCell.Placement.leading`.
    pub const LEADING: NsGridCellPlacement = NsGridCellPlacement(2);

    /// `AppKit.NSGridCell.Placement.trailing`.
    pub const TRAILING: NsGridCellPlacement = NsGridCellPlacement(3);

    /// `AppKit.NSGridCell.Placement.center`.
    pub const CENTER: NsGridCellPlacement = NsGridCellPlacement(4);

    /// `AppKit.NSGridCell.Placement.fill`.
    pub const FILL: NsGridCellPlacement = NsGridCellPlacement(5);
}
