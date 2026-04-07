pub mod ultra_complex {
    #![allow(warnings)]
    use std::cell::RefCell;
    use std::fmt::{Debug, Display};
    use std::rc::Rc;
    enum Expr<T> {
        Number(T),
        Add(Box<Expr<T>>, Box<Expr<T>>),
        Mul(Box<Expr<T>>, Box<Expr<T>>),
        Neg(Box<Expr<T>>),
        Var(String),
    }
    #[automatically_derived]
    impl<T: ::core::clone::Clone> ::core::clone::Clone for Expr<T> {
        #[inline]
        fn clone(&self) -> Expr<T> {
            match self {
                Expr::Number(__self_0) => {
                    Expr::Number(::core::clone::Clone::clone(__self_0))
                }
                Expr::Add(__self_0, __self_1) => {
                    Expr::Add(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Expr::Mul(__self_0, __self_1) => {
                    Expr::Mul(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                    )
                }
                Expr::Neg(__self_0) => Expr::Neg(::core::clone::Clone::clone(__self_0)),
                Expr::Var(__self_0) => Expr::Var(::core::clone::Clone::clone(__self_0)),
            }
        }
    }
    #[automatically_derived]
    impl<T: ::core::fmt::Debug> ::core::fmt::Debug for Expr<T> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                Expr::Number(__self_0) => {
                    ::core::fmt::Formatter::debug_tuple_field1_finish(
                        f,
                        "Number",
                        &__self_0,
                    )
                }
                Expr::Add(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_tuple_field2_finish(
                        f,
                        "Add",
                        __self_0,
                        &__self_1,
                    )
                }
                Expr::Mul(__self_0, __self_1) => {
                    ::core::fmt::Formatter::debug_tuple_field2_finish(
                        f,
                        "Mul",
                        __self_0,
                        &__self_1,
                    )
                }
                Expr::Neg(__self_0) => {
                    ::core::fmt::Formatter::debug_tuple_field1_finish(
                        f,
                        "Neg",
                        &__self_0,
                    )
                }
                Expr::Var(__self_0) => {
                    ::core::fmt::Formatter::debug_tuple_field1_finish(
                        f,
                        "Var",
                        &__self_0,
                    )
                }
            }
        }
    }
    impl<T> Expr<T>
    where
        T: Copy + Default,
    {
        fn map<U, F>(self, mut f: F) -> Expr<U>
        where
            F: FnMut(T) -> U,
        {
            use Expr::*;
            match self {
                Number(n) => Number(f(n)),
                Add(a, b) => Add(Box::new(a.map(&mut f)), Box::new(b.map(&mut f))),
                Mul(a, b) => Mul(Box::new(a.map(&mut f)), Box::new(b.map(&mut f))),
                Neg(x) => Neg(Box::new(x.map(&mut f))),
                Var(name) => Var(name),
            }
        }
    }
    trait ToOutput {
        type Output;
        fn to_output(&self) -> Self::Output;
    }
    impl ToOutput for i32 {
        type Output = String;
        fn to_output(&self) -> Self::Output {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("i32: {0}", self))
            })
        }
    }
    impl<T> ToOutput for Vec<T>
    where
        T: Display,
    {
        type Output = String;
        fn to_output(&self) -> Self::Output {
            self.iter()
                .enumerate()
                .map(|(i, v)| ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("#{0} = {1}", i, v))
                }))
                .collect::<Vec<_>>()
                .join(", ")
        }
    }
    trait Container {
        type Item;
        fn len(&self) -> usize;
        fn get(&self, idx: usize) -> Option<&Self::Item>;
    }
    impl<T> Container for Vec<T> {
        type Item = T;
        fn len(&self) -> usize {
            Vec::len(self)
        }
        fn get(&self, idx: usize) -> Option<&Self::Item> {
            Vec::get(self, idx)
        }
    }
    fn describe_container<C>(c: &C) -> String
    where
        C: Container,
        C::Item: Debug,
    {
        let mut s = ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("len = {0}", c.len()))
        });
        if let Some(first) = c.get(0) {
            s.push_str(
                &::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!(", first = {0:?}", first))
                }),
            );
        }
        s
    }
    trait Shape: Debug {
        fn area(&self) -> f64;
    }
    struct Circle {
        r: f64,
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Circle {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field1_finish(
                f,
                "Circle",
                "r",
                &&self.r,
            )
        }
    }
    struct Rect {
        w: f64,
        h: f64,
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Rect {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "Rect",
                "w",
                &self.w,
                "h",
                &&self.h,
            )
        }
    }
    impl Shape for Circle {
        fn area(&self) -> f64 {
            std::f64::consts::PI * self.r * self.r
        }
    }
    impl Shape for Rect {
        fn area(&self) -> f64 {
            self.w * self.h
        }
    }
    fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
        shapes.iter().map(|s| s.area()).sum()
    }
    fn closure_weirdness() -> usize {
        let mut counter = 0;
        let mut f = || {
            counter += 1;
            counter
        };
        let a = f();
        let b = f();
        let captured = String::from("move me");
        let g = move || captured.len() + counter;
        a + b + g()
    }
    struct SharedState {
        inner: Rc<RefCell<i32>>,
    }
    #[automatically_derived]
    impl ::core::clone::Clone for SharedState {
        #[inline]
        fn clone(&self) -> SharedState {
            SharedState {
                inner: ::core::clone::Clone::clone(&self.inner),
            }
        }
    }
    impl SharedState {
        fn new() -> Self {
            Self {
                inner: Rc::new(RefCell::new(0)),
            }
        }
        fn inc(&self) {
            *self.inner.borrow_mut() += 1;
        }
        fn get(&self) -> i32 {
            *self.inner.borrow()
        }
    }
    struct Tracker<'a> {
        label: &'a str,
        log: Rc<RefCell<Vec<String>>>,
    }
    impl<'a> Drop for Tracker<'a> {
        fn drop(&mut self) {
            self.log
                .borrow_mut()
                .push(
                    ::alloc::__export::must_use({
                        ::alloc::fmt::format(format_args!("Dropping: {0}", self.label))
                    }),
                );
        }
    }
    fn scoped_drop_example(log: Rc<RefCell<Vec<String>>>) {
        {
            let _t1 = Tracker {
                label: "inner-1",
                log: log.clone(),
            };
            let _t2 = Tracker {
                label: "inner-2",
                log: log.clone(),
            };
        }
        let _t3 = Tracker { label: "outer", log };
    }
    async fn async_add(x: i32, y: i32) -> i32 {
        x + y
    }
    async fn async_chain(xs: Vec<i32>) -> i32 {
        let sum1 = async_add(xs.iter().sum(), 10).await;
        async_add(sum1, xs.len() as i32).await
    }
    fn even_len_strings(v: Vec<String>) -> impl Iterator<Item = String> {
        v.into_iter().filter(|x| x.to_string().len() % 2 == 0)
    }
    fn even_len_ints(v: Vec<i32>) -> impl Iterator<Item = i32> {
        v.into_iter().filter(|x| x.to_string().len() % 2 == 0)
    }
    fn labelled_loops(xs: &[i32]) -> i32 {
        'outer: for (i, x) in xs.iter().enumerate() {
            let mut y = *x;
            'inner: loop {
                if y == 0 {
                    continue 'outer;
                }
                if y == 1 {
                    break 'inner;
                }
                y -= 1;
            }
            if i == 2 {
                break 'outer;
            }
        }
        xs.iter().sum()
    }
    fn parse_and_sum(xs: &[&str]) -> Result<i32, String> {
        xs.iter()
            .map(|s| s.parse::<i32>().map_err(|e| e.to_string()))
            .collect::<Result<Vec<_>, _>>()
            .map(|nums| nums.iter().map(|x| x * 2).sum())
    }
    fn inference_fun() {
        let v = [1, 2, 3];
        let _: Vec<_> = v.iter().map(|x| x * 2).collect();
        let s = "42";
        let _n = s.parse::<i32>().unwrap();
    }
    fn main() {
        let expr: Expr<i32> = Expr::Add(
            Box::new(Expr::Number(1)),
            Box::new(Expr::Mul(Box::new(Expr::Number(2)), Box::new(Expr::Number(3)))),
        );
        let expr_doubled = expr.clone().map(|x| x * 2);
        {
            ::std::io::_print(
                format_args!("expr = {0:?}, doubled = {1:?}\n", expr, expr_doubled),
            );
        };
        let nums = <[_]>::into_vec(::alloc::boxed::box_new([10, 20, 30]));
        {
            ::std::io::_print(format_args!("nums to_output: {0}\n", nums.to_output()));
        };
        {
            ::std::io::_print(
                format_args!(
                    "describe_container(nums): {0}\n",
                    describe_container(&nums),
                ),
            );
        };
        let shapes: Vec<Box<dyn Shape>> = <[_]>::into_vec(
            ::alloc::boxed::box_new([
                Box::new(Circle { r: 2.0 }),
                Box::new(Rect { w: 3.0, h: 4.0 }),
            ]),
        );
        {
            ::std::io::_print(format_args!("total_area = {0}\n", total_area(&shapes)));
        };
        {
            ::std::io::_print(
                format_args!("closure_weirdness = {0}\n", closure_weirdness()),
            );
        };
        let state = SharedState::new();
        let state2 = state.clone();
        state.inc();
        state2.inc();
        {
            ::std::io::_print(format_args!("shared state = {0}\n", state.get()));
        };
        let log = Rc::new(RefCell::new(Vec::new()));
        scoped_drop_example(log.clone());
        {
            ::std::io::_print(format_args!("drop log: {0:?}\n", log.borrow()));
        };
        let fut = async_chain(<[_]>::into_vec(::alloc::boxed::box_new([1, 2, 3, 4])));
        {
            ::std::io::_print(
                format_args!(
                    "async_chain result (fake): {0}\n",
                    futures_executor::block_on(fut),
                ),
            );
        };
        {
            ::std::io::_print(
                format_args!(
                    "weird_match(Some(5))  = {0}\n",
                    {
                        let value = Some(5);
                        match value {
                            Some(x) if x > 10 => {
                                ::alloc::__export::must_use({
                                    ::alloc::fmt::format(format_args!("big: {0}", x))
                                })
                            }
                            Some(x @ 1..=10) => {
                                ::alloc::__export::must_use({
                                    ::alloc::fmt::format(format_args!("small: {0}", x))
                                })
                            }
                            Some(_) => "other".to_string(),
                            None => "none".to_string(),
                        }
                    },
                ),
            );
        };
        {
            ::std::io::_print(
                format_args!(
                    "weird_match(Some(20)) = {0}\n",
                    {
                        let value = Some(20);
                        match value {
                            Some(x) if x > 10 => {
                                ::alloc::__export::must_use({
                                    ::alloc::fmt::format(format_args!("big: {0}", x))
                                })
                            }
                            Some(x @ 1..=10) => {
                                ::alloc::__export::must_use({
                                    ::alloc::fmt::format(format_args!("small: {0}", x))
                                })
                            }
                            Some(_) => "other".to_string(),
                            None => "none".to_string(),
                        }
                    },
                ),
            );
        };
        {
            ::std::io::_print(
                format_args!(
                    "weird_match(None)     = {0}\n",
                    {
                        let value = None;
                        match value {
                            Some(x) if x > 10 => {
                                ::alloc::__export::must_use({
                                    ::alloc::fmt::format(format_args!("big: {0}", x))
                                })
                            }
                            Some(x @ 1..=10) => {
                                ::alloc::__export::must_use({
                                    ::alloc::fmt::format(format_args!("small: {0}", x))
                                })
                            }
                            Some(_) => "other".to_string(),
                            None => "none".to_string(),
                        }
                    },
                ),
            );
        };
        let strs = <[_]>::into_vec(
            ::alloc::boxed::box_new([
                "hi".to_string(),
                "hello".to_string(),
                "rust".to_string(),
            ]),
        );
        let ints = <[_]>::into_vec(::alloc::boxed::box_new([1, 22, 333, 4444]));
        {
            ::std::io::_print(
                format_args!(
                    "even_len_strings: {0:?}\n",
                    even_len_strings(strs).collect::<Vec<_>>(),
                ),
            );
        };
        {
            ::std::io::_print(
                format_args!(
                    "even_len_ints: {0:?}\n",
                    even_len_ints(ints).collect::<Vec<_>>(),
                ),
            );
        };
        {
            ::std::io::_print(
                format_args!("labelled_loops = {0}\n", labelled_loops(&[1, 2, 3, 4])),
            );
        };
        match parse_and_sum(&["1", "2", "3"]) {
            Ok(sum) => {
                ::std::io::_print(format_args!("parse_and_sum ok = {0}\n", sum));
            }
            Err(e) => {
                ::std::io::_print(format_args!("parse_and_sum err = {0}\n", e));
            }
        }
        inference_fun();
    }
}
