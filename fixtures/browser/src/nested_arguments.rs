//! Operation argument structs nested directly inside one another, flattened into the
//! operation's arguments in order.

pub enum Absent {}

#[cfg_attr(rydshift, rydshift_tool::web(interface = "CanvasRenderingContext2D"))]
pub struct Context {
    absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct Rectangle {
    pub x: f64,
    pub y: f64,
    pub size: Size,
}

impl Context {
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fillRect"))]
    pub fn fill_rect(&self, rectangle: Rectangle) {
        let _ = rectangle;
        match self.absent {}
    }
}

pub fn fill(context: &Context, x: f64, y: f64) {
    context.fill_rect(Rectangle {
        x,
        y,
        size: Size {
            width: 10.0,
            height: 20.0,
        },
    });
}
