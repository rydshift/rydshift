// What `contact-picker` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.contacts`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.contacts`).
    #[cfg_attr(rydshift, rydshift::host(getter = "contacts"))]
    pub fn contacts(&self, feature: crate::features::NavigatorContacts) -> ContactsManager {
        let _ = feature;
        match self.absent {}
    }
}

/// The enumeration `ContactProperty`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ContactProperty {
    #[cfg_attr(rydshift, rydshift::host(value = "address"))]
    Address,
    #[cfg_attr(rydshift, rydshift::host(value = "email"))]
    Email,
    #[cfg_attr(rydshift, rydshift::host(value = "icon"))]
    Icon,
    #[cfg_attr(rydshift, rydshift::host(value = "name"))]
    Name,
    #[cfg_attr(rydshift, rydshift::host(value = "tel"))]
    Tel,
}

/// The dictionary `ContactInfo`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ContactInfo {
    #[cfg_attr(rydshift, rydshift::host(member = "address"))]
    pub address: Option<Vec<ContactAddress>>,
    #[cfg_attr(rydshift, rydshift::host(member = "email"))]
    pub email: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "icon"))]
    pub icon: Option<Vec<Blob>>,
    #[cfg_attr(rydshift, rydshift::host(member = "name"))]
    pub name: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "tel"))]
    pub tel: Option<Vec<String>>,
}

/// The dictionary `ContactsSelectOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ContactsSelectOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "multiple"))]
    pub multiple: Option<bool>,
}
