// What `contact-picker` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ContactAddress`: [MDN](https://developer.mozilla.org/docs/Web/API/ContactAddress).
/// Shipped by Blink, not by every engine (browser-compat-data `api.ContactAddress`).
#[cfg_attr(rydshift, rydshift::host(interface = "ContactAddress"))]
pub struct ContactAddress {
    pub(in crate::sys) absent: Absent,
}

impl Clone for ContactAddress {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ContactAddress {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ContactAddress {}

impl Handle for ContactAddress {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ContactAddress {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ContactAddress"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ContactAddress {
    /// `ContactAddress.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContactAddress.toJSON`).
    #[cfg_attr(rydshift, rydshift::host(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }

    /// `ContactAddress.city`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContactAddress.city`).
    #[cfg_attr(rydshift, rydshift::host(getter = "city"))]
    pub fn city(&self) -> String {
        match self.absent {}
    }

    /// `ContactAddress.country`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContactAddress.country`).
    #[cfg_attr(rydshift, rydshift::host(getter = "country"))]
    pub fn country(&self) -> String {
        match self.absent {}
    }

    /// `ContactAddress.dependentLocality`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContactAddress.dependentLocality`).
    #[cfg_attr(rydshift, rydshift::host(getter = "dependentLocality"))]
    pub fn dependent_locality(&self) -> String {
        match self.absent {}
    }

    /// `ContactAddress.organization`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContactAddress.organization`).
    #[cfg_attr(rydshift, rydshift::host(getter = "organization"))]
    pub fn organization(&self) -> String {
        match self.absent {}
    }

    /// `ContactAddress.phone`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContactAddress.phone`).
    #[cfg_attr(rydshift, rydshift::host(getter = "phone"))]
    pub fn phone(&self) -> String {
        match self.absent {}
    }

    /// `ContactAddress.postalCode`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContactAddress.postalCode`).
    #[cfg_attr(rydshift, rydshift::host(getter = "postalCode"))]
    pub fn postal_code(&self) -> String {
        match self.absent {}
    }

    /// `ContactAddress.recipient`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContactAddress.recipient`).
    #[cfg_attr(rydshift, rydshift::host(getter = "recipient"))]
    pub fn recipient(&self) -> String {
        match self.absent {}
    }

    /// `ContactAddress.region`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContactAddress.region`).
    #[cfg_attr(rydshift, rydshift::host(getter = "region"))]
    pub fn region(&self) -> String {
        match self.absent {}
    }

    /// `ContactAddress.sortingCode`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContactAddress.sortingCode`).
    #[cfg_attr(rydshift, rydshift::host(getter = "sortingCode"))]
    pub fn sorting_code(&self) -> String {
        match self.absent {}
    }
}

impl ContactAddress {
    /// `ContactAddress.addressLine`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContactAddress.addressLine`).
    #[cfg_attr(rydshift, rydshift::host(getter = "addressLine"))]
    pub fn address_line(&self) -> Vec<String> {
        match self.absent {}
    }
}

/// `ContactsManager`: [MDN](https://developer.mozilla.org/docs/Web/API/ContactsManager).
/// Shipped by Blink, not by every engine (browser-compat-data `api.ContactsManager`).
#[cfg_attr(rydshift, rydshift::host(interface = "ContactsManager"))]
pub struct ContactsManager {
    pub(in crate::sys) absent: Absent,
}

impl Clone for ContactsManager {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ContactsManager {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ContactsManager {}

impl Handle for ContactsManager {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ContactsManager {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ContactsManager"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ContactsManager {
    /// `ContactsManager.getProperties`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContactsManager.getProperties`).
    #[cfg_attr(rydshift, rydshift::host(method = "getProperties", promise))]
    pub fn get_properties(&self) -> Promised<Vec<ContactProperty>> {
        match self.absent {}
    }

    /// `ContactsManager.select`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContactsManager.select`).
    #[cfg_attr(rydshift, rydshift::host(method = "select", throws, promise))]
    pub fn select(
        &self,
        properties: &[ContactProperty],
    ) -> Promised<Result<Vec<ContactInfo>, JsError>> {
        let _ = properties;
        match self.absent {}
    }

    /// `ContactsManager.select`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContactsManager.select`).
    #[cfg_attr(rydshift, rydshift::host(method = "select", throws, promise))]
    pub fn select_with_options(
        &self,
        properties: &[ContactProperty],
        options: &ContactsSelectOptions,
    ) -> Promised<Result<Vec<ContactInfo>, JsError>> {
        let _ = (properties, options);
        match self.absent {}
    }
}
