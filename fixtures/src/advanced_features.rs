//! Advanced Rust Features Test Module
//!
//! This module tests various advanced Rust features including:
//! - Module declarations (mod)
//! - Static variables
//! - Unsafe blocks and functions
//! - Enum struct variant patterns
//! - BigInt literals (i64, u64, i128, u128)
//! - Inherent methods on structs and enums
//! - Trait definitions with methods

// =============================================================================
// Test 1: BigInt Literals (i64, u64, i128, u128)
// =============================================================================

pub fn test_bigint_literals() -> i64 {
    let big_i64: i64 = 9007199254740993i64; // Larger than MAX_SAFE_INTEGER
    let big_u64: u64 = 18446744073709551615u64; // Max u64
    let big_i128: i128 = 170141183460469231731687303715884105727i128; // Max i128
    let big_u128: u128 = 340282366920938463463374607431768211455u128; // Max u128

    let _integer_boundaries = (big_u64, big_i128, big_u128);
    big_i64
}

pub fn test_bigint_arithmetic() -> i64 {
    let a: i64 = 1000000000000i64;
    let b: i64 = 2000000000000i64;
    a + b
}

// =============================================================================
// Test 2: Static Variables
// =============================================================================

pub static STATIC_NUMBER: i32 = 42;
pub static STATIC_STRING: &str = "Hello, World!";
pub static mut MUTABLE_STATIC: i32 = 0;

pub fn get_static_number() -> i32 {
    STATIC_NUMBER
}

pub fn get_static_string() -> &'static str {
    STATIC_STRING
}

// =============================================================================
// Test 3: Enum with Struct Variants
// =============================================================================

pub enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor { r: u8, g: u8, b: u8 },
}

pub fn process_message(msg: Message) -> String {
    match msg {
        Message::Quit => "Quit message".to_string(),
        Message::Move { x, y } => format!("Move to ({}, {})", x, y),
        Message::Write(text) => format!("Write: {}", text),
        Message::ChangeColor { r, g, b } => format!("Color: rgb({}, {}, {})", r, g, b),
    }
}

pub fn create_move_message(x: i32, y: i32) -> Message {
    Message::Move { x, y }
}

pub fn create_color_message(r: u8, g: u8, b: u8) -> Message {
    Message::ChangeColor { r, g, b }
}

// =============================================================================
// Test 4: Struct with Inherent Methods
// =============================================================================

pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }

    pub fn origin() -> Self {
        Point { x: 0.0, y: 0.0 }
    }

    pub fn distance_from_origin(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn translate(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
    }
}

pub fn test_point_methods() -> f64 {
    let p = Point::new(3.0, 4.0);
    p.distance_from_origin()
}

// =============================================================================
// Test 5: Enum with Inherent Methods
// =============================================================================

pub enum TrafficLight {
    Red,
    Yellow,
    Green,
}

impl TrafficLight {
    pub fn duration(&self) -> i32 {
        match self {
            TrafficLight::Red => 60,
            TrafficLight::Yellow => 5,
            TrafficLight::Green => 45,
        }
    }

    pub fn next(&self) -> TrafficLight {
        match self {
            TrafficLight::Red => TrafficLight::Green,
            TrafficLight::Yellow => TrafficLight::Red,
            TrafficLight::Green => TrafficLight::Yellow,
        }
    }

    pub fn is_stop(&self) -> bool {
        match self {
            TrafficLight::Red | TrafficLight::Yellow => true,
            TrafficLight::Green => false,
        }
    }
}

pub fn test_traffic_light() -> i32 {
    let light = TrafficLight::Red;
    light.duration()
}

// =============================================================================
// Test 6: Trait Definition with Methods
// =============================================================================

pub trait Drawable {
    fn draw(&self) -> String;
    fn area(&self) -> f64;
    fn name(&self) -> String {
        "Unnamed".to_string()
    }
}

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Drawable for Rectangle {
    fn draw(&self) -> String {
        format!("Drawing rectangle {}x{}", self.width, self.height)
    }

    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn name(&self) -> String {
        "Rectangle".to_string()
    }
}

pub struct Circle {
    pub radius: f64,
}

impl Drawable for Circle {
    fn draw(&self) -> String {
        format!("Drawing circle with radius {}", self.radius)
    }

    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

pub fn test_drawable_rectangle() -> f64 {
    let rect = Rectangle {
        width: 10.0,
        height: 5.0,
    };
    rect.area()
}

pub fn test_drawable_circle() -> f64 {
    let circle = Circle { radius: 5.0 };
    circle.area()
}

// =============================================================================
// Test 7: Type Alias
// =============================================================================

pub type Kilometers = f64;
pub type Miles = f64;
pub type Point2D = (f64, f64);
pub type ResultString = Result<String, String>;

pub fn convert_km_to_miles(km: Kilometers) -> Miles {
    km * 0.621371
}

pub fn distance_point2d(p1: Point2D, p2: Point2D) -> f64 {
    let dx = p2.0 - p1.0;
    let dy = p2.1 - p1.1;
    (dx * dx + dy * dy).sqrt()
}

// =============================================================================
// Test 8: Module (inline)
// =============================================================================

pub mod math_utils {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn multiply(a: i32, b: i32) -> i32 {
        a * b
    }

    pub fn is_even(n: i32) -> bool {
        n % 2 == 0
    }
}

pub fn test_module_functions() -> i32 {
    math_utils::add(10, 20)
}

// =============================================================================
// Test 9: Unsafe Functions and Blocks
// =============================================================================

/// # Safety
///
/// This fixture performs no unsafe operation; the marker exercises unsafe calls.
pub unsafe fn unsafe_function() -> i32 {
    // This function is marked unsafe
    42
}

pub fn function_with_unsafe_block() -> i32 {
    unsafe { unsafe_function() }
}

// =============================================================================
// Test 10: Complex Pattern Matching with Struct Variants
// =============================================================================

pub enum Event {
    Click { x: i32, y: i32, button: String },
    KeyPress { key: String, modifiers: Vec<String> },
    Scroll { delta_x: f64, delta_y: f64 },
    Custom { name: String, data: String },
}

pub fn describe_event(event: Event) -> String {
    match event {
        Event::Click { x, y, button } => {
            format!("Click at ({}, {}) with {} button", x, y, button)
        }
        Event::KeyPress { key, modifiers } if modifiers.is_empty() => {
            format!("Key press: {}", key)
        }
        Event::KeyPress { key, modifiers } => {
            format!("Key press: {} with modifiers: {:?}", key, modifiers)
        }
        Event::Scroll { delta_x, delta_y } => {
            format!("Scroll by ({}, {})", delta_x, delta_y)
        }
        Event::Custom { name, data } => {
            format!("Custom event '{}': {}", name, data)
        }
    }
}

// =============================================================================
// Test 11: Async Context (async functions)
// =============================================================================

pub async fn async_fetch_data() -> String {
    "fetched data".to_string()
}

pub async fn async_process() -> i32 {
    let data = async_fetch_data().await;
    data.len() as i32
}

pub fn block_on<F: std::future::Future>(future: F) -> F::Output {
    let waker = std::task::Waker::noop();
    let mut context = std::task::Context::from_waker(waker);
    let mut pinned_future = std::pin::pin!(future);
    loop {
        match pinned_future.as_mut().poll(&mut context) {
            std::task::Poll::Ready(output) => return output,
            std::task::Poll::Pending => std::thread::yield_now(),
        }
    }
}

pub fn main() {
    println!("test_bigint_literals() = {:?}", test_bigint_literals());
    println!("test_bigint_arithmetic() = {:?}", test_bigint_arithmetic());
    println!("get_static_number() = {:?}", get_static_number());
    println!("get_static_string() = {:?}", get_static_string());
    for message in [
        Message::Quit,
        create_move_message(10, 20),
        Message::Write("Hello World".to_string()),
        create_color_message(255, 128, 64),
    ] {
        println!("process_message(message) = {:?}", process_message(message));
    }
    let mut point = Point::origin();
    point.translate(3.0, 4.0);
    println!(
        "point.distance_from_origin() = {:?}",
        point.distance_from_origin()
    );
    println!("test_point_methods() = {:?}", test_point_methods());
    for light in [TrafficLight::Red, TrafficLight::Yellow, TrafficLight::Green] {
        println!("light.duration() = {:?}", light.duration());
        println!("light.is_stop() = {:?}", light.is_stop());
        println!("light.next().duration() = {:?}", light.next().duration());
    }
    println!("test_traffic_light() = {:?}", test_traffic_light());
    let rectangle = Rectangle {
        width: 10.0,
        height: 5.0,
    };
    let circle = Circle { radius: 5.0 };
    println!("rectangle.draw() = {:?}", rectangle.draw());
    println!("rectangle.name() = {:?}", rectangle.name());
    println!("circle.draw() = {:?}", circle.draw());
    println!("circle.name() = {:?}", circle.name());
    println!(
        "test_drawable_rectangle() = {:?}",
        test_drawable_rectangle()
    );
    println!("test_drawable_circle() = {:?}", test_drawable_circle());
    println!("convert_km_to_miles(0.0) = {:?}", convert_km_to_miles(0.0));
    println!(
        "convert_km_to_miles(100.0) = {:?}",
        convert_km_to_miles(100.0)
    );
    println!(
        "distance_point2d((0, 0), (3, 4)) = {:?}",
        distance_point2d((0.0, 0.0), (3.0, 4.0))
    );
    println!("math_utils::add(10, 20) = {:?}", math_utils::add(10, 20));
    println!(
        "math_utils::multiply(6, 7) = {:?}",
        math_utils::multiply(6, 7)
    );
    println!("math_utils::is_even(10) = {:?}", math_utils::is_even(10));
    println!("math_utils::is_even(7) = {:?}", math_utils::is_even(7));
    println!("test_module_functions() = {:?}", test_module_functions());
    println!(
        "function_with_unsafe_block() = {:?}",
        function_with_unsafe_block()
    );
    for event in [
        Event::Click {
            x: 2,
            y: 3,
            button: "left".to_string(),
        },
        Event::KeyPress {
            key: "a".to_string(),
            modifiers: Vec::new(),
        },
        Event::KeyPress {
            key: "s".to_string(),
            modifiers: vec!["ctrl".to_string()],
        },
        Event::Scroll {
            delta_x: -1.5,
            delta_y: 2.0,
        },
        Event::Custom {
            name: "ready".to_string(),
            data: "yes".to_string(),
        },
    ] {
        println!("describe_event(event) = {:?}", describe_event(event));
    }
    println!(
        "block_on(async_fetch_data()) = {:?}",
        block_on(async_fetch_data())
    );
    println!(
        "block_on(async_process()) = {:?}",
        block_on(async_process())
    );
}
