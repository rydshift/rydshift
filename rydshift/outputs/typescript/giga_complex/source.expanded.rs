pub mod giga_complex {
    #![allow(warnings)]
    use std::ops::Add;
    struct Vector2 {
        x: i32,
        y: i32,
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Vector2 {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "Vector2",
                "x",
                &self.x,
                "y",
                &&self.y,
            )
        }
    }
    #[automatically_derived]
    #[doc(hidden)]
    unsafe impl ::core::clone::TrivialClone for Vector2 {}
    #[automatically_derived]
    impl ::core::clone::Clone for Vector2 {
        #[inline]
        fn clone(&self) -> Vector2 {
            let _: ::core::clone::AssertParamIsClone<i32>;
            *self
        }
    }
    #[automatically_derived]
    impl ::core::marker::Copy for Vector2 {}
    impl Add for Vector2 {
        type Output = Vector2;
        fn add(self, other: Vector2) -> Vector2 {
            Vector2 {
                x: self.x + other.x,
                y: self.y + other.y,
            }
        }
    }
    fn level_1() {
        let v1 = Vector2 { x: 1, y: 2 };
        let v2 = Vector2 { x: 3, y: 4 };
        let v3 = v1 + v2;
        {
            ::std::io::_print(format_args!("{0:?}\n", v3));
        };
    }
    use std::ops::Deref;
    struct SmartBox<T> {
        value: T,
    }
    impl<T> Deref for SmartBox<T> {
        type Target = T;
        fn deref(&self) -> &T {
            &self.value
        }
    }
    struct User {
        name: String,
    }
    impl User {
        fn say_hello(&self) {
            {
                ::std::io::_print(format_args!("Hello {0}\n", self.name));
            };
        }
    }
    fn level_2() {
        let my_box = SmartBox {
            value: User { name: "Rust".to_string() },
        };
        my_box.say_hello();
    }
    use std::cell::RefCell;
    fn level_3() {
        let data = RefCell::new(5);
        let mut mut_ref_1 = data.borrow_mut();
        let mut mut_ref_2 = data.borrow_mut();
        *mut_ref_1 += 1;
        *mut_ref_2 += 1;
    }
    use std::sync::Mutex;
    static GLOBAL_LOCK: Mutex<i32> = Mutex::new(0);
    fn dangerous_function() {
        let _guard = GLOBAL_LOCK.lock().unwrap();
    }
    fn level_4() {
        dangerous_function();
        let _guard2 = GLOBAL_LOCK.lock().unwrap();
    }
    fn level_5() {
        let x = "5";
        let x = x.parse::<i32>().unwrap();
        let x = x + 5;
        {
            ::std::io::_print(format_args!("{0}\n", x));
        };
    }
}
