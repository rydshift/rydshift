// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUICore.SizeDependentTextVariant`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.SizeDependentTextVariant")
)]
pub struct SizeDependentTextVariant {
    pub(crate) absent: Absent,
}

impl Clone for SizeDependentTextVariant {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUICore.SlideTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.SlideTransition")
)]
pub struct SlideTransition {
    pub(crate) absent: Absent,
}

impl Clone for SlideTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SlideTransition {
    /// `SwiftUICore.SlideTransition.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> SlideTransition {
        platform.never()
    }
}

/// `SwiftUICore.Spacer`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Spacer"))]
pub struct Spacer {
    pub(crate) absent: Absent,
}

impl Clone for Spacer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.SpatialEventCollection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SpatialEventCollection")
)]
pub struct SpatialEventCollection {
    pub(crate) absent: Absent,
}

impl Clone for SpatialEventCollection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SpatialEventCollection {
    /// `SwiftUI.SpatialEventCollection.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get_spatial_event_collection_event_id(
        &self,
        index: &SpatialEventCollectionEventId,
    ) -> Option<SpatialEventCollectionEvent> {
        let _ = index;
        match self.absent {}
    }

    /// `SwiftUI.SpatialEventCollection.makeIterator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeIterator()"))]
    pub fn make_iterator(&self) -> SpatialEventCollectionIterator {
        match self.absent {}
    }

    /// `SwiftUI.SpatialEventCollection.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> SpatialEventCollectionIndex {
        match self.absent {}
    }

    /// `SwiftUI.SpatialEventCollection.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> SpatialEventCollectionIndex {
        match self.absent {}
    }

    /// `SwiftUI.SpatialEventCollection.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get_spatial_event_collection_index(
        &self,
        position: &SpatialEventCollectionIndex,
    ) -> SpatialEventCollectionEvent {
        let _ = position;
        match self.absent {}
    }

    /// `SwiftUI.SpatialEventCollection.index(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(after:)"))]
    pub fn index_(&self, i: &SpatialEventCollectionIndex) -> SpatialEventCollectionIndex {
        let _ = i;
        match self.absent {}
    }
}

/// `SwiftUI.SpatialEventCollection.Event`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SpatialEventCollection.Event")
)]
pub struct SpatialEventCollectionEvent {
    pub(crate) absent: Absent,
}

impl Clone for SpatialEventCollectionEvent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SpatialEventCollectionEvent {
    /// `SwiftUI.SpatialEventCollection.Event.id`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "id"))]
    pub fn id(&self) -> SpatialEventCollectionEventId {
        match self.absent {}
    }

    /// Sets `SwiftUI.SpatialEventCollection.Event.id`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "id", set))]
    pub fn set_id(&mut self, value: &SpatialEventCollectionEventId) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.SpatialEventCollection.Event.timestamp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timestamp"))]
    pub fn timestamp(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.SpatialEventCollection.Event.timestamp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timestamp", set))]
    pub fn set_timestamp(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.SpatialEventCollection.Event.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `SwiftUI.SpatialEventCollection.Event.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location", set))]
    pub fn set_location(&mut self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.SpatialEventCollection.Event.phase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "phase"))]
    pub fn phase(&self) -> SpatialEventCollectionEventPhase {
        match self.absent {}
    }

    /// Sets `SwiftUI.SpatialEventCollection.Event.phase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "phase", set))]
    pub fn set_phase(&mut self, value: SpatialEventCollectionEventPhase) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.SpatialEventCollection.Event.modifierKeys`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modifierKeys"))]
    pub fn modifier_keys(&self) -> EventModifiers {
        match self.absent {}
    }

    /// Sets `SwiftUI.SpatialEventCollection.Event.modifierKeys`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modifierKeys", set))]
    pub fn set_modifier_keys(&mut self, value: &EventModifiers) {
        let _ = value;
        match self.absent {}
    }
}
