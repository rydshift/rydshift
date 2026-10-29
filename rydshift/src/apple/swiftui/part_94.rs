// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl SpatialEventCollectionEvent {
    /// `SwiftUI.SpatialEventCollection.Event.inputDevicePose`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "inputDevicePose",
            available = "macOS 26.0, iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn input_device_pose(
        &self,
        since: SinceMacos26_0Ios18_0Catalyst18_0,
    ) -> Option<SpatialEventCollectionEventInputDevicePose> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `SwiftUI.SpatialEventCollection.Event.inputDevicePose`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "inputDevicePose",
            set,
            available = "macOS 26.0, iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn set_input_device_pose(
        &mut self,
        since: SinceMacos26_0Ios18_0Catalyst18_0,
        value: Option<&SpatialEventCollectionEventInputDevicePose>,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `SwiftUI.SpatialEventCollection.Event.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.SpatialEventCollection.Event.ID`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SpatialEventCollection.Event.ID")
)]
pub struct SpatialEventCollectionEventId {
    pub(crate) absent: Absent,
}

impl Clone for SpatialEventCollectionEventId {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SpatialEventCollectionEventId {
    /// `SwiftUI.SpatialEventCollection.Event.ID.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.SpatialEventCollection.Event.InputDevicePose`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SpatialEventCollection.Event.InputDevicePose")
)]
pub struct SpatialEventCollectionEventInputDevicePose {
    pub(crate) absent: Absent,
}

impl Clone for SpatialEventCollectionEventInputDevicePose {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SpatialEventCollectionEventInputDevicePose {
    /// `SwiftUI.SpatialEventCollection.Event.InputDevicePose.altitude`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "altitude"))]
    pub fn altitude(&self) -> Angle {
        match self.absent {}
    }

    /// Sets `SwiftUI.SpatialEventCollection.Event.InputDevicePose.altitude`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "altitude", set))]
    pub fn set_altitude(&mut self, value: &Angle) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.SpatialEventCollection.Event.InputDevicePose.azimuth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "azimuth"))]
    pub fn azimuth(&self) -> Angle {
        match self.absent {}
    }

    /// Sets `SwiftUI.SpatialEventCollection.Event.InputDevicePose.azimuth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "azimuth", set))]
    pub fn set_azimuth(&mut self, value: &Angle) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.SpatialEventCollection.Event.InputDevicePose.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.SpatialEventCollection.Event.Phase`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUI.SpatialEventCollection.Event.Phase")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SpatialEventCollectionEventPhase {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "active"))]
    Active,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ended"))]
    Ended,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cancelled"))]
    Cancelled,
}

/// `SwiftUI.SpatialEventCollection.Index`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SpatialEventCollection.Index")
)]
pub struct SpatialEventCollectionIndex {
    pub(crate) absent: Absent,
}

impl Clone for SpatialEventCollectionIndex {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.SpatialEventCollection.Iterator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SpatialEventCollection.Iterator")
)]
pub struct SpatialEventCollectionIterator {
    pub(crate) absent: Absent,
}

impl Clone for SpatialEventCollectionIterator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SpatialEventCollectionIterator {
    /// `SwiftUI.SpatialEventCollection.Iterator.next()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "next()"))]
    pub fn next_(&mut self) -> Option<SpatialEventCollectionEvent> {
        match self.absent {}
    }
}

/// `SwiftUI.SpatialEventGesture`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SpatialEventGesture")
)]
pub struct SpatialEventGesture {
    pub(crate) absent: Absent,
}

impl Clone for SpatialEventGesture {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.SpatialTapGesture`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SpatialTapGesture")
)]
pub struct SpatialTapGesture {
    pub(crate) absent: Absent,
}

impl Clone for SpatialTapGesture {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SpatialTapGesture {
    /// `SwiftUI.SpatialTapGesture.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// Sets `SwiftUI.SpatialTapGesture.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count", set))]
    pub fn set_count(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }
}
