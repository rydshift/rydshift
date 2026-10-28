//@ backend: swift
// A binding of a platform the back end does not reach is an error wherever it is used.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Console"))]
pub struct Console {
    _handle: (),
}

impl Console {
//~^ ERROR rydshift: `Console` is a binding of the web, which the `swift` back end does not reach
//~^^ HELP the `swift` back end reaches the bindings of Apple's platforms
    #[cfg_attr(rydshift, rydshift_tool::web(method = "log"))]
    pub fn log(&self, _text: &str) {}
    //~^ ERROR rydshift: `Console` is a binding of the web
    //~^^ ERROR rydshift: `Console::log` is a binding of the web
}

pub fn greet(console: &Console) {
    //~^ ERROR rydshift: `Console` is a binding of the web
    console.log("hello");
    //~^ ERROR rydshift: `Console::log` is a binding of the web
}
