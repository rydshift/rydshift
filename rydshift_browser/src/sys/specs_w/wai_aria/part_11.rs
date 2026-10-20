// What `wai-aria` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ElementInternals {
    /// `ElementInternals.ariaSelected`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaSelected"))]
    pub fn aria_selected(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaSelected`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaSelected"))]
    pub fn set_aria_selected(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaSetSize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaSetSize"))]
    pub fn aria_set_size(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaSetSize`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaSetSize"))]
    pub fn set_aria_set_size(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaSort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaSort"))]
    pub fn aria_sort(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaSort`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaSort"))]
    pub fn set_aria_sort(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaValueMax`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaValueMax"))]
    pub fn aria_value_max(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaValueMax`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaValueMax"))]
    pub fn set_aria_value_max(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaValueMin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaValueMin"))]
    pub fn aria_value_min(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaValueMin`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaValueMin"))]
    pub fn set_aria_value_min(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

impl ElementInternals {
    /// `ElementInternals.ariaValueNow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaValueNow"))]
    pub fn aria_value_now(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaValueNow`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaValueNow"))]
    pub fn set_aria_value_now(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaValueText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaValueText"))]
    pub fn aria_value_text(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaValueText`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaValueText"))]
    pub fn set_aria_value_text(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

/// The dictionary `AriaNotificationOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct AriaNotificationOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "priority"))]
    pub priority: Option<AriaNotifyPriority>,
}

/// The enumeration `AriaNotifyPriority`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AriaNotifyPriority {
    #[cfg_attr(rydshift, rydshift::host(value = "normal"))]
    Normal,
    #[cfg_attr(rydshift, rydshift::host(value = "high"))]
    High,
}
