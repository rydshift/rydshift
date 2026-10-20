// What `wai-aria` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ElementInternals {
    /// `ElementInternals.ariaPosInSet`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaPosInSet"))]
    pub fn aria_pos_in_set(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaPosInSet`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaPosInSet"))]
    pub fn set_aria_pos_in_set(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaPressed`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaPressed"))]
    pub fn aria_pressed(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaPressed`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaPressed"))]
    pub fn set_aria_pressed(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaReadOnly`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaReadOnly"))]
    pub fn aria_read_only(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaReadOnly`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaReadOnly"))]
    pub fn set_aria_read_only(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaRelevant`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaRelevant"))]
    pub fn aria_relevant(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaRelevant`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaRelevant"))]
    pub fn set_aria_relevant(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaRequired`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaRequired"))]
    pub fn aria_required(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaRequired`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaRequired"))]
    pub fn set_aria_required(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

impl ElementInternals {
    /// `ElementInternals.ariaRoleDescription`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaRoleDescription"))]
    pub fn aria_role_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaRoleDescription`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaRoleDescription"))]
    pub fn set_aria_role_description(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaRowCount`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaRowCount"))]
    pub fn aria_row_count(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaRowCount`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaRowCount"))]
    pub fn set_aria_row_count(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaRowIndex`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaRowIndex"))]
    pub fn aria_row_index(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaRowIndex`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaRowIndex"))]
    pub fn set_aria_row_index(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaRowIndexText`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ElementInternals.ariaRowIndexText`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaRowIndexText"))]
    pub fn aria_row_index_text(
        &self,
        feature: crate::features::ElementInternalsAriaRowIndexText,
    ) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `ElementInternals.ariaRowIndexText`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ElementInternals.ariaRowIndexText`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaRowIndexText"))]
    pub fn set_aria_row_index_text(
        &self,
        feature: crate::features::ElementInternalsAriaRowIndexText,
        value: Option<&str>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `ElementInternals.ariaRowSpan`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaRowSpan"))]
    pub fn aria_row_span(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaRowSpan`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaRowSpan"))]
    pub fn set_aria_row_span(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}
