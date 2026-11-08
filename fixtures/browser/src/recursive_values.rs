//! A recursive dictionary handed to a callback is converted member by member until its end.

pub enum Absent {}

#[cfg_attr(rydshift, rydshift_tool::web(interface = "EventTarget"))]
pub struct Target {
    absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
pub struct Node {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "value"))]
    pub value: u8,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "next"))]
    pub next: Option<Box<Node>>,
}

impl Target {
    #[cfg_attr(rydshift, rydshift_tool::web(runtime = "callback"))]
    pub fn callback(&self, closure: Box<dyn FnMut(Node)>) {
        let _ = closure;
        match self.absent {}
    }
}

pub fn observe(target: &Target) {
    target.callback(Box::new(|mut node| {
        let mut total = 0_u8;
        loop {
            total = total.wrapping_add(node.value);
            let Some(next) = node.next else {
                break;
            };
            node = *next;
        }
        println!("{total}");
    }))
}
