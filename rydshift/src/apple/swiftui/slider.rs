// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.Slider`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Slider"))]
pub struct Slider<Label: View, ValueLabel: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
    value_label: PhantomData<ValueLabel>,
}

impl<Label: View, ValueLabel: View> Clone for Slider<Label, ValueLabel> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.label, self.value_label);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Slider` to `SwiftUI.View`.
impl<Label: View, ValueLabel: View> View for Slider<Label, ValueLabel> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label, self.value_label);
        main.never::<SomeView>()
    }
}

/// `SwiftUI.Spacer`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Spacer"))]
pub struct Spacer {
    pub(crate) absent: Absent,
}

impl Clone for Spacer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Spacer` to `SwiftUI.View`.
impl View for Spacer {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl Spacer {
    /// `SwiftUI.Spacer.init(minLength:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(minLength:)", measured = "minLength")
    )]
    pub fn with_min_length(platform: Platform, min_length: Option<f64>) -> Spacer {
        let _ = min_length;
        platform.never()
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
