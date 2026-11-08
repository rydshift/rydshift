//! Values borrowed for the duration of a callback invocation.

use std::marker::PhantomData;

pub enum Absent {}

#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Notification"))]
pub struct Notification {
    pub absent: Absent,
}

#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Notification.Name")
)]
pub struct NotificationName {
    pub absent: Absent,
}

#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NotificationCenter")
)]
pub struct NotificationCenter {
    pub absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.OperationQueue"))]
pub struct OperationQueue {
    pub absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSObject"))]
pub struct NsObject {
    pub absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Dispatch.DispatchQueue"))]
pub struct DispatchQueue {
    pub absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.FileHandle"))]
pub struct FileHandle {
    pub absent: Absent,
}

#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "ObjectiveC.NSObjectProtocol")
)]
pub struct Observer {
    pub absent: Absent,
    pub local: PhantomData<*const ()>,
}

impl NotificationCenter {
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "addObserver(forName:object:queue:using:)",
            callback = "hopped"
        )
    )]
    pub fn observe(
        &self,
        name: Option<&NotificationName>,
        object: Option<&NsObject>,
        queue: Option<&OperationQueue>,
        block: Box<dyn FnMut(&Notification)>,
    ) -> Observer {
        let _ = (name, object, queue, block);
        match self.absent {}
    }
}

impl FileHandle {
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "readabilityHandler", set, callback = "hopped")
    )]
    pub fn set_readability_handler(&self, block: Box<dyn FnMut(FileHandle)>) {
        let _ = block;
        match self.absent {}
    }
}

impl DispatchQueue {
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "sync(execute:)", callback = "hopped")
    )]
    pub fn sync_bool(&self, block: Box<dyn FnMut() -> bool>) -> bool {
        let _ = block;
        match self.absent {}
    }
}

pub fn main() {
    let value = String::from("borrowed");
    let mut count = 0;
    let mut callback = |borrowed: &str| {
        count += 1;
        println!("{borrowed} {} {count}", borrowed.len());
    };
    callback(&value);
}
