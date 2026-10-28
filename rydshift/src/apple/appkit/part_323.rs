// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsScrubber {
    /// `AppKit.NSScrubber.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous"))]
    pub fn is_continuous(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubber.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous", set))]
    pub fn set_is_continuous(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubber.floatsSelectionViews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "floatsSelectionViews"))]
    pub fn floats_selection_views(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubber.floatsSelectionViews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "floatsSelectionViews", set))]
    pub fn set_floats_selection_views(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubber.selectionBackgroundStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionBackgroundStyle"))]
    pub fn selection_background_style(&self) -> Option<NsScrubberSelectionStyle> {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubber.selectionBackgroundStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectionBackgroundStyle", set)
    )]
    pub fn set_selection_background_style(&self, value: Option<&NsScrubberSelectionStyle>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubber.selectionOverlayStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionOverlayStyle"))]
    pub fn selection_overlay_style(&self) -> Option<NsScrubberSelectionStyle> {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubber.selectionOverlayStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectionOverlayStyle", set)
    )]
    pub fn set_selection_overlay_style(&self, value: Option<&NsScrubberSelectionStyle>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubber.showsArrowButtons`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsArrowButtons"))]
    pub fn shows_arrow_buttons(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubber.showsArrowButtons`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsArrowButtons", set))]
    pub fn set_shows_arrow_buttons(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsScrubber {
    /// `AppKit.NSScrubber.showsAdditionalContentIndicators`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsAdditionalContentIndicators")
    )]
    pub fn shows_additional_content_indicators(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubber.showsAdditionalContentIndicators`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsAdditionalContentIndicators", set)
    )]
    pub fn set_shows_additional_content_indicators(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubber.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubber.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubber.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView"))]
    pub fn background_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubber.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView", set))]
    pub fn set_background_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubber.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsScrubber {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSScrubber.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsScrubber {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSScrubber.reloadData()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadData()"))]
    pub fn reload_data(&self) {
        match self.absent {}
    }

    /// `AppKit.NSScrubber.performSequentialBatchUpdates(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "performSequentialBatchUpdates(_:)", callback = "during")
    )]
    pub fn perform_sequential_batch_updates(&self, update_block: Box<dyn FnMut()>) {
        let _ = update_block;
        match self.absent {}
    }
}

impl NsScrubber {
    /// `AppKit.NSScrubber.insertItems(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertItems(at:)"))]
    pub fn insert_items(&self, indexes: &IndexSet) {
        let _ = indexes;
        match self.absent {}
    }

    /// `AppKit.NSScrubber.removeItems(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItems(at:)"))]
    pub fn remove_items(&self, indexes: &IndexSet) {
        let _ = indexes;
        match self.absent {}
    }

    /// `AppKit.NSScrubber.reloadItems(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadItems(at:)"))]
    pub fn reload_items(&self, indexes: &IndexSet) {
        let _ = indexes;
        match self.absent {}
    }

    /// `AppKit.NSScrubber.moveItem(at:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveItem(at:to:)"))]
    pub fn move_item(&self, old_index: isize, new_index: isize) {
        let _ = (old_index, new_index);
        match self.absent {}
    }

    /// `AppKit.NSScrubber.scrollItem(at:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollItem(at:to:)"))]
    pub fn scroll_item(&self, index: isize, alignment: NsScrubberAlignment) {
        let _ = (index, alignment);
        match self.absent {}
    }

    /// `AppKit.NSScrubber.itemViewForItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "itemViewForItem(at:)"))]
    pub fn item_view_for_item(&self, index: isize) -> Option<NsScrubberItemView> {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSScrubber.register(_:forItemIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "register(_:forItemIdentifier:)")
    )]
    pub fn register(&self, nib: Option<&NsNib>, item_identifier: &NsUserInterfaceItemIdentifier) {
        let _ = (nib, item_identifier);
        match self.absent {}
    }

    /// `AppKit.NSScrubber.makeItem(withIdentifier:owner:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeItem(withIdentifier:owner:)")
    )]
    pub fn make_item(
        &self,
        item_identifier: &NsUserInterfaceItemIdentifier,
        owner: Option<&NsObject>,
    ) -> Option<NsScrubberItemView> {
        let _ = (item_identifier, owner);
        match self.absent {}
    }

    /// `AppKit.NSScrubber.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsScrubber {
        main.never()
    }
}
