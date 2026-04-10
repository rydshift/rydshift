pub mod hyper_complex {
    #![allow(warnings)]
    //! Hyper-Complex Rust file to stress a Rust→TypeScript translator
    //! - primitives, bigints, options, results, tuples
    //! - structs (unit/tuple/named), enums (simple/complex), pattern matching with guards
    //! - generics with where bounds, associated types, const generics
    //! - iterators, closures, destructuring, lifetimes, references, smart pointers
    //! - macros: println!, eprintln!, format!, vec!, panic!, assert!, dbg!, unreachable!
    //! - methods with self, &self, &mut self; trait impls; newtypes; type aliases
    use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
    use std::fmt::{self, Debug, Display};
    use std::marker::PhantomData;
    use std::ops::{Add, Deref, Index, IndexMut};
    use std::rc::Rc;
    use std::sync::Arc;
    const ANSWER: i32 = 42;
    const PLANCK: f64 = 6.62607015e-34;
    const FLAG: bool = true;
    const EMOJI: char = '🦀';
    type UserId = u128;
    pub struct Cents(pub u64);
    #[automatically_derived]
    #[doc(hidden)]
    unsafe impl ::core::clone::TrivialClone for Cents {}
    #[automatically_derived]
    impl ::core::clone::Clone for Cents {
        #[inline]
        fn clone(&self) -> Cents {
            let _: ::core::clone::AssertParamIsClone<u64>;
            *self
        }
    }
    #[automatically_derived]
    impl ::core::marker::Copy for Cents {}
    #[automatically_derived]
    impl ::core::marker::StructuralPartialEq for Cents {}
    #[automatically_derived]
    impl ::core::cmp::PartialEq for Cents {
        #[inline]
        fn eq(&self, other: &Cents) -> bool {
            self.0 == other.0
        }
    }
    #[automatically_derived]
    impl ::core::cmp::Eq for Cents {
        #[inline]
        #[doc(hidden)]
        #[coverage(off)]
        fn assert_receiver_is_total_eq(&self) -> () {
            let _: ::core::cmp::AssertParamIsEq<u64>;
        }
    }
    #[automatically_derived]
    impl ::core::cmp::PartialOrd for Cents {
        #[inline]
        fn partial_cmp(
            &self,
            other: &Cents,
        ) -> ::core::option::Option<::core::cmp::Ordering> {
            ::core::cmp::PartialOrd::partial_cmp(&self.0, &other.0)
        }
    }
    #[automatically_derived]
    impl ::core::cmp::Ord for Cents {
        #[inline]
        fn cmp(&self, other: &Cents) -> ::core::cmp::Ordering {
            ::core::cmp::Ord::cmp(&self.0, &other.0)
        }
    }
    #[automatically_derived]
    impl ::core::hash::Hash for Cents {
        #[inline]
        fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
            ::core::hash::Hash::hash(&self.0, state)
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Cents {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_tuple_field1_finish(f, "Cents", &&self.0)
        }
    }
    #[automatically_derived]
    impl ::core::default::Default for Cents {
        #[inline]
        fn default() -> Cents {
            Cents(::core::default::Default::default())
        }
    }
    impl Add for Cents {
        type Output = Self;
        fn add(self, rhs: Self) -> Self {
            Cents(self.0 + rhs.0)
        }
    }
    pub struct Tagged<T>(pub T, pub &'static str);
    #[automatically_derived]
    impl<T: ::core::clone::Clone> ::core::clone::Clone for Tagged<T> {
        #[inline]
        fn clone(&self) -> Tagged<T> {
            Tagged(
                ::core::clone::Clone::clone(&self.0),
                ::core::clone::Clone::clone(&self.1),
            )
        }
    }
    #[automatically_derived]
    impl<T: ::core::fmt::Debug> ::core::fmt::Debug for Tagged<T> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_tuple_field2_finish(
                f,
                "Tagged",
                &self.0,
                &&self.1,
            )
        }
    }
    #[automatically_derived]
    impl<T> ::core::marker::StructuralPartialEq for Tagged<T> {}
    #[automatically_derived]
    impl<T: ::core::cmp::PartialEq> ::core::cmp::PartialEq for Tagged<T> {
        #[inline]
        fn eq(&self, other: &Tagged<T>) -> bool {
            self.0 == other.0 && self.1 == other.1
        }
    }
    #[automatically_derived]
    impl<T: ::core::cmp::Eq> ::core::cmp::Eq for Tagged<T> {
        #[inline]
        #[doc(hidden)]
        #[coverage(off)]
        fn assert_receiver_is_total_eq(&self) -> () {
            let _: ::core::cmp::AssertParamIsEq<T>;
            let _: ::core::cmp::AssertParamIsEq<&'static str>;
        }
    }
    #[automatically_derived]
    impl<T: ::core::hash::Hash> ::core::hash::Hash for Tagged<T> {
        #[inline]
        fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
            ::core::hash::Hash::hash(&self.0, state);
            ::core::hash::Hash::hash(&self.1, state)
        }
    }
    pub trait Summarize {
        fn summary(&self) -> String;
    }
    pub trait Container {
        type Item;
        fn len(&self) -> usize;
        fn get(&self, i: usize) -> Option<&Self::Item>;
    }
    pub trait Mathy<T>
    where
        T: Add<Output = T> + Copy + Debug,
    {
        fn add_three(a: T, b: T, c: T) -> T {
            match a + b + c {
                tmp => {
                    {
                        ::std::io::_eprint(
                            format_args!(
                                "[{0}:{1}:{2}] {3} = {4:#?}\n",
                                "rydshift/src/lib/hyper_complex.rs",
                                59u32,
                                9u32,
                                "a + b + c",
                                &&tmp as &dyn ::std::fmt::Debug,
                            ),
                        );
                    };
                    tmp
                }
            }
        }
    }
    pub struct Matrix<T, const R: usize, const C: usize>(pub [[T; C]; R]);
    #[automatically_derived]
    impl<T: ::core::clone::Clone, const R: usize, const C: usize> ::core::clone::Clone
    for Matrix<T, R, C> {
        #[inline]
        fn clone(&self) -> Matrix<T, R, C> {
            Matrix(::core::clone::Clone::clone(&self.0))
        }
    }
    #[automatically_derived]
    impl<T: ::core::fmt::Debug, const R: usize, const C: usize> ::core::fmt::Debug
    for Matrix<T, R, C> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_tuple_field1_finish(f, "Matrix", &&self.0)
        }
    }
    #[automatically_derived]
    impl<T, const R: usize, const C: usize> ::core::marker::StructuralPartialEq
    for Matrix<T, R, C> {}
    #[automatically_derived]
    impl<
        T: ::core::cmp::PartialEq,
        const R: usize,
        const C: usize,
    > ::core::cmp::PartialEq for Matrix<T, R, C> {
        #[inline]
        fn eq(&self, other: &Matrix<T, R, C>) -> bool {
            self.0 == other.0
        }
    }
    impl<T: Default + Copy, const R: usize, const C: usize> Matrix<T, R, C> {
        pub fn zeros() -> Self {
            Self([[T::default(); C]; R])
        }
        pub fn at(&self, r: usize, c: usize) -> Option<&T> {
            self.0.get(r).and_then(|row| row.get(c))
        }
    }
    impl<T, const R: usize, const C: usize> Index<(usize, usize)> for Matrix<T, R, C> {
        type Output = T;
        fn index(&self, idx: (usize, usize)) -> &Self::Output {
            &self.0[idx.0][idx.1]
        }
    }
    impl<T, const R: usize, const C: usize> IndexMut<(usize, usize)>
    for Matrix<T, R, C> {
        fn index_mut(&mut self, idx: (usize, usize)) -> &mut Self::Output {
            &mut self.0[idx.0][idx.1]
        }
    }
    pub struct User {
        pub id: UserId,
        pub name: String,
        pub age: u32,
        pub balance: Cents,
        pub tags: Vec<String>,
        pub prefs: BTreeMap<String, String>,
    }
    #[automatically_derived]
    impl ::core::clone::Clone for User {
        #[inline]
        fn clone(&self) -> User {
            User {
                id: ::core::clone::Clone::clone(&self.id),
                name: ::core::clone::Clone::clone(&self.name),
                age: ::core::clone::Clone::clone(&self.age),
                balance: ::core::clone::Clone::clone(&self.balance),
                tags: ::core::clone::Clone::clone(&self.tags),
                prefs: ::core::clone::Clone::clone(&self.prefs),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for User {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            let names: &'static _ = &["id", "name", "age", "balance", "tags", "prefs"];
            let values: &[&dyn ::core::fmt::Debug] = &[
                &self.id,
                &self.name,
                &self.age,
                &self.balance,
                &self.tags,
                &&self.prefs,
            ];
            ::core::fmt::Formatter::debug_struct_fields_finish(f, "User", names, values)
        }
    }
    #[automatically_derived]
    impl ::core::marker::StructuralPartialEq for User {}
    #[automatically_derived]
    impl ::core::cmp::PartialEq for User {
        #[inline]
        fn eq(&self, other: &User) -> bool {
            self.age == other.age && self.id == other.id && self.name == other.name
                && self.balance == other.balance && self.tags == other.tags
                && self.prefs == other.prefs
        }
    }
    #[automatically_derived]
    impl ::core::default::Default for User {
        #[inline]
        fn default() -> User {
            User {
                id: ::core::default::Default::default(),
                name: ::core::default::Default::default(),
                age: ::core::default::Default::default(),
                balance: ::core::default::Default::default(),
                tags: ::core::default::Default::default(),
                prefs: ::core::default::Default::default(),
            }
        }
    }
    pub struct Point(pub f64, pub f64);
    #[automatically_derived]
    impl ::core::clone::Clone for Point {
        #[inline]
        fn clone(&self) -> Point {
            Point(
                ::core::clone::Clone::clone(&self.0),
                ::core::clone::Clone::clone(&self.1),
            )
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Point {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_tuple_field2_finish(
                f,
                "Point",
                &self.0,
                &&self.1,
            )
        }
    }
    #[automatically_derived]
    impl ::core::marker::StructuralPartialEq for Point {}
    #[automatically_derived]
    impl ::core::cmp::PartialEq for Point {
        #[inline]
        fn eq(&self, other: &Point) -> bool {
            self.0 == other.0 && self.1 == other.1
        }
    }
    pub struct Unit;
    #[automatically_derived]
    impl ::core::clone::Clone for Unit {
        #[inline]
        fn clone(&self) -> Unit {
            Unit
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Unit {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::write_str(f, "Unit")
        }
    }
    #[automatically_derived]
    impl ::core::marker::StructuralPartialEq for Unit {}
    #[automatically_derived]
    impl ::core::cmp::PartialEq for Unit {
        #[inline]
        fn eq(&self, other: &Unit) -> bool {
            true
        }
    }
    #[automatically_derived]
    impl ::core::cmp::Eq for Unit {
        #[inline]
        #[doc(hidden)]
        #[coverage(off)]
        fn assert_receiver_is_total_eq(&self) -> () {}
    }
    #[automatically_derived]
    impl ::core::hash::Hash for Unit {
        #[inline]
        fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {}
    }
    impl Summarize for User {
        fn summary(&self) -> String {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("{0} ({1})", self.name, self.age))
            })
        }
    }
    impl Container for Vec<User> {
        type Item = User;
        fn len(&self) -> usize {
            Vec::len(self)
        }
        fn get(&self, i: usize) -> Option<&Self::Item> {
            self.as_slice().get(i)
        }
    }
    impl<T: Add<Output = T> + Copy + Debug> Mathy<T> for () {}
    pub enum Status {
        Active,
        Inactive,
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Status {
        #[inline]
        fn clone(&self) -> Status {
            match self {
                Status::Active => Status::Active,
                Status::Inactive => Status::Inactive,
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Status {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::write_str(
                f,
                match self {
                    Status::Active => "Active",
                    Status::Inactive => "Inactive",
                },
            )
        }
    }
    #[automatically_derived]
    impl ::core::marker::StructuralPartialEq for Status {}
    #[automatically_derived]
    impl ::core::cmp::PartialEq for Status {
        #[inline]
        fn eq(&self, other: &Status) -> bool {
            let __self_discr = ::core::intrinsics::discriminant_value(self);
            let __arg1_discr = ::core::intrinsics::discriminant_value(other);
            __self_discr == __arg1_discr
        }
    }
    pub enum Message {
        Quit,
        Move { x: i32, y: i32 },
        Write(String),
        ChangeColor(u8, u8, u8),
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Message {
        #[inline]
        fn clone(&self) -> Message {
            match self {
                Message::Quit => Message::Quit,
                Message::Move { x: __self_0, y: __self_1 } => {
                    Message::Move {
                        x: ::core::clone::Clone::clone(__self_0),
                        y: ::core::clone::Clone::clone(__self_1),
                    }
                }
                Message::Write(__self_0) => {
                    Message::Write(::core::clone::Clone::clone(__self_0))
                }
                Message::ChangeColor(__self_0, __self_1, __self_2) => {
                    Message::ChangeColor(
                        ::core::clone::Clone::clone(__self_0),
                        ::core::clone::Clone::clone(__self_1),
                        ::core::clone::Clone::clone(__self_2),
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Message {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                Message::Quit => ::core::fmt::Formatter::write_str(f, "Quit"),
                Message::Move { x: __self_0, y: __self_1 } => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "Move",
                        "x",
                        __self_0,
                        "y",
                        &__self_1,
                    )
                }
                Message::Write(__self_0) => {
                    ::core::fmt::Formatter::debug_tuple_field1_finish(
                        f,
                        "Write",
                        &__self_0,
                    )
                }
                Message::ChangeColor(__self_0, __self_1, __self_2) => {
                    ::core::fmt::Formatter::debug_tuple_field3_finish(
                        f,
                        "ChangeColor",
                        __self_0,
                        __self_1,
                        &__self_2,
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl ::core::marker::StructuralPartialEq for Message {}
    #[automatically_derived]
    impl ::core::cmp::PartialEq for Message {
        #[inline]
        fn eq(&self, other: &Message) -> bool {
            let __self_discr = ::core::intrinsics::discriminant_value(self);
            let __arg1_discr = ::core::intrinsics::discriminant_value(other);
            __self_discr == __arg1_discr
                && match (self, other) {
                    (
                        Message::Move { x: __self_0, y: __self_1 },
                        Message::Move { x: __arg1_0, y: __arg1_1 },
                    ) => __self_0 == __arg1_0 && __self_1 == __arg1_1,
                    (Message::Write(__self_0), Message::Write(__arg1_0)) => {
                        __self_0 == __arg1_0
                    }
                    (
                        Message::ChangeColor(__self_0, __self_1, __self_2),
                        Message::ChangeColor(__arg1_0, __arg1_1, __arg1_2),
                    ) => {
                        __self_0 == __arg1_0 && __self_1 == __arg1_1
                            && __self_2 == __arg1_2
                    }
                    _ => true,
                }
        }
    }
    pub enum AppError {
        NotFound,
        Invalid(String),
        Io { code: i32, reason: String },
    }
    #[automatically_derived]
    impl ::core::clone::Clone for AppError {
        #[inline]
        fn clone(&self) -> AppError {
            match self {
                AppError::NotFound => AppError::NotFound,
                AppError::Invalid(__self_0) => {
                    AppError::Invalid(::core::clone::Clone::clone(__self_0))
                }
                AppError::Io { code: __self_0, reason: __self_1 } => {
                    AppError::Io {
                        code: ::core::clone::Clone::clone(__self_0),
                        reason: ::core::clone::Clone::clone(__self_1),
                    }
                }
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for AppError {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                AppError::NotFound => ::core::fmt::Formatter::write_str(f, "NotFound"),
                AppError::Invalid(__self_0) => {
                    ::core::fmt::Formatter::debug_tuple_field1_finish(
                        f,
                        "Invalid",
                        &__self_0,
                    )
                }
                AppError::Io { code: __self_0, reason: __self_1 } => {
                    ::core::fmt::Formatter::debug_struct_field2_finish(
                        f,
                        "Io",
                        "code",
                        __self_0,
                        "reason",
                        &__self_1,
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl ::core::marker::StructuralPartialEq for AppError {}
    #[automatically_derived]
    impl ::core::cmp::PartialEq for AppError {
        #[inline]
        fn eq(&self, other: &AppError) -> bool {
            let __self_discr = ::core::intrinsics::discriminant_value(self);
            let __arg1_discr = ::core::intrinsics::discriminant_value(other);
            __self_discr == __arg1_discr
                && match (self, other) {
                    (AppError::Invalid(__self_0), AppError::Invalid(__arg1_0)) => {
                        __self_0 == __arg1_0
                    }
                    (
                        AppError::Io { code: __self_0, reason: __self_1 },
                        AppError::Io { code: __arg1_0, reason: __arg1_1 },
                    ) => __self_0 == __arg1_0 && __self_1 == __arg1_1,
                    _ => true,
                }
        }
    }
    impl Display for AppError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                AppError::NotFound => f.write_fmt(format_args!("NotFound")),
                AppError::Invalid(s) => f.write_fmt(format_args!("Invalid({0})", s)),
                AppError::Io { code, reason } => {
                    f.write_fmt(format_args!("Io({0}, {1})", code, reason))
                }
            }
        }
    }
    impl std::error::Error for AppError {}
    pub struct RefHolder<'a> {
        pub s: &'a str,
    }
    #[automatically_derived]
    impl<'a> ::core::fmt::Debug for RefHolder<'a> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field1_finish(
                f,
                "RefHolder",
                "s",
                &&self.s,
            )
        }
    }
    #[automatically_derived]
    impl<'a> ::core::marker::StructuralPartialEq for RefHolder<'a> {}
    #[automatically_derived]
    impl<'a> ::core::cmp::PartialEq for RefHolder<'a> {
        #[inline]
        fn eq(&self, other: &RefHolder<'a>) -> bool {
            self.s == other.s
        }
    }
    pub fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
        if x.len() >= y.len() { x } else { y }
    }
    pub fn accumulate<T>(values: &[T]) -> usize
    where
        for<'a> &'a T: Into<&'a T>,
    {
        values.len()
    }
    pub fn add_generic<T>(a: T, b: T) -> T
    where
        T: Add<Output = T> + Copy + Debug,
    {
        match a + b {
            tmp => {
                {
                    ::std::io::_eprint(
                        format_args!(
                            "[{0}:{1}:{2}] {3} = {4:#?}\n",
                            "rydshift/src/lib/hyper_complex.rs",
                            185u32,
                            5u32,
                            "a + b",
                            &&tmp as &dyn ::std::fmt::Debug,
                        ),
                    );
                };
                tmp
            }
        }
    }
    pub fn histogram(words: &[String]) -> BTreeMap<String, usize> {
        let mut map = BTreeMap::new();
        for w in words {
            *map.entry(w.clone()).or_insert(0) += 1;
        }
        map
    }
    pub fn transform_numbers(nums: &[i64]) -> Vec<i128> {
        nums.iter()
            .enumerate()
            .filter(|(i, _)| i % 2 == 0)
            .map(|(_, n)| i128::from(*n) * 2)
            .take(10)
            .collect()
    }
    pub struct Boxed<T>(pub Box<T>);
    #[automatically_derived]
    impl<T: ::core::clone::Clone> ::core::clone::Clone for Boxed<T> {
        #[inline]
        fn clone(&self) -> Boxed<T> {
            Boxed(::core::clone::Clone::clone(&self.0))
        }
    }
    #[automatically_derived]
    impl<T: ::core::fmt::Debug> ::core::fmt::Debug for Boxed<T> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_tuple_field1_finish(f, "Boxed", &&self.0)
        }
    }
    impl<T> Deref for Boxed<T> {
        type Target = T;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }
    pub fn shared_users(u: User) -> (Rc<User>, Arc<User>) {
        (Rc::new(u.clone()), Arc::new(u))
    }
    pub fn handle_message(msg: Message) -> String {
        match msg {
            Message::Quit => "quit".to_string(),
            Message::Move { x, y } if x == 0 && y == 0 => "origin".into(),
            Message::Move { x, y } => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("move to ({0}, {1})", x, y))
                })
            }
            Message::Write(s) if s.is_empty() => "empty".into(),
            Message::Write(s) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("write: {0}", s))
                })
            }
            Message::ChangeColor(r, g, b) if r == 0 && g == 0 && b == 0 => "black".into(),
            Message::ChangeColor(r, g, b) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("rgb({0},{1},{2})", r, g, b))
                })
            }
        }
    }
    pub fn parse_positive(s: &str) -> Result<u32, AppError> {
        let n: u32 = s.parse().map_err(|_| AppError::Invalid(s.to_string()))?;
        if n == 0 {
            return Err(AppError::Invalid("zero".into()));
        }
        Ok(n)
    }
    pub fn first_even(nums: &[i32]) -> Option<i32> {
        nums.iter().cloned().find(|n| n % 2 == 0)
    }
    pub const fn tri(n: usize) -> usize {
        n * (n + 1) / 2
    }
    pub struct Id<T> {
        raw: u128,
        _marker: PhantomData<T>,
    }
    #[automatically_derived]
    impl<T: ::core::fmt::Debug> ::core::fmt::Debug for Id<T> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "Id",
                "raw",
                &self.raw,
                "_marker",
                &&self._marker,
            )
        }
    }
    #[automatically_derived]
    impl<T: ::core::default::Default> ::core::default::Default for Id<T> {
        #[inline]
        fn default() -> Id<T> {
            Id {
                raw: ::core::default::Default::default(),
                _marker: ::core::default::Default::default(),
            }
        }
    }
    impl<T> Id<T> {
        pub fn new(raw: u128) -> Self {
            Self { raw, _marker: PhantomData }
        }
        pub fn raw(&self) -> u128 {
            self.raw
        }
    }
    pub fn collections_lab() -> (VecDeque<i32>, HashSet<String>, HashMap<String, i64>) {
        let mut dq = VecDeque::from([1, 2, 3]);
        dq.push_front(0);
        dq.push_back(4);
        let mut set = HashSet::new();
        for s in ["a", "b", "c", "a"] {
            set.insert(s.to_string());
        }
        let mut map = HashMap::new();
        for (k, v) in [("x", 1i64), ("y", 2), ("z", 3)] {
            map.insert(k.to_string(), v);
        }
        (dq, set, map)
    }
    pub fn matrix_demo() -> i32 {
        let mut m: Matrix<i32, 2, 3> = Matrix([[1, 2, 3], [4, 5, 6]]);
        m[(1, 2)] += 10;
        let s: i32 = m.0.iter().flatten().copied().sum();
        s
    }
    pub fn lookup_user(
        map: &HashMap<UserId, User>,
        id: UserId,
    ) -> Result<&User, AppError> {
        map.get(&id).ok_or(AppError::NotFound)
    }
    fn main() {
        let a: i32 = ANSWER;
        let b: i64 = 9_007_199_254_740_992;
        let c: u128 = 1_000_000_000_000_000_000_000_000_000_000u128;
        let pi: f64 = std::f64::consts::PI;
        let ok: bool = FLAG;
        let letter: char = EMOJI;
        {
            ::std::io::_print(
                format_args!("prims: {0} {1} {2} {3} {4} {5}\n", a, b, c, pi, ok, letter),
            );
        };
        {
            ::std::io::_eprint(
                format_args!(
                    "stderr: {0}\n",
                    ::alloc::__export::must_use({
                        ::alloc::fmt::format(format_args!("Cents: {0:?}", Cents(123)))
                    }),
                ),
            );
        };
        let u = User {
            id: 7,
            name: "Jakob".to_string(),
            age: 25,
            balance: Cents(2500),
            tags: <[_]>::into_vec(
                ::alloc::boxed::box_new(["dev".into(), "rust".into()]),
            ),
            prefs: BTreeMap::from([("theme".into(), "dark".into())]),
        };
        if !(u.age > 18) {
            {
                ::core::panicking::panic_fmt(format_args!("must be adult"));
            }
        }
        {
            ::std::io::_print(format_args!("summary = {0}\n", u.summary()));
        };
        let p = Point(1.0, 2.5);
        let _unit = Unit;
        let Point(x, y) = p;
        {
            ::std::io::_print(format_args!("point: {0}, {1}\n", x, y));
        };
        let s1 = String::from("alpha");
        let s2 = String::from("alphabet");
        let longer = longest(&s1, &s2);
        let holder = RefHolder { s: longer };
        match &holder {
            tmp => {
                {
                    ::std::io::_eprint(
                        format_args!(
                            "[{0}:{1}:{2}] {3} = {4:#?}\n",
                            "rydshift/src/lib/hyper_complex.rs",
                            347u32,
                            5u32,
                            "&holder",
                            &&tmp as &dyn ::std::fmt::Debug,
                        ),
                    );
                };
                tmp
            }
        };
        let maybe = first_even(&[1, 3, 5, 8, 9]);
        {
            ::std::io::_print(format_args!("first_even: {0}\n", maybe.unwrap_or(-1)));
        };
        match parse_positive("13") {
            Ok(n) => {
                ::std::io::_print(format_args!("n={0}\n", n));
            }
            Err(e) => {
                ::std::io::_eprint(format_args!("err={0}\n", e));
            }
        }
        let nums: Vec<i64> = (0..=20).collect();
        let tx = transform_numbers(&nums);
        {
            ::std::io::_print(format_args!("transform: {0:?}\n", tx));
        };
        let words = <[_]>::into_vec(
            ::alloc::boxed::box_new([
                "ab".to_string(),
                "cd".to_string(),
                "ab".to_string(),
            ]),
        );
        let hist = histogram(&words);
        for (i, (k, v)) in hist.iter().enumerate() {
            {
                ::std::io::_print(format_args!("#{0} {1} -> {2}\n", i, k, v));
            };
        }
        let (_rcu, _arcu) = shared_users(u.clone());
        let boxed = Boxed(Box::new(u.balance));
        {
            ::std::io::_print(format_args!("boxed cents = {0}\n", boxed.0.0));
        };
        let (dq, set, map) = collections_lab();
        {
            ::std::io::_print(
                format_args!(
                    "dq={0:?} set.len={1} has_x={2}\n",
                    dq,
                    set.len(),
                    map.contains_key("x"),
                ),
            );
        };
        let sum = matrix_demo();
        {
            ::std::io::_print(format_args!("matrix sum = {0}\n", sum));
        };
        for msg in [
            Message::Quit,
            Message::Move { x: 0, y: 0 },
            Message::Move { x: 3, y: -2 },
            Message::Write(String::new()),
            Message::Write("hey".into()),
            Message::ChangeColor(0, 0, 0),
            Message::ChangeColor(10, 20, 30),
        ] {
            {
                ::std::io::_print(format_args!("msg -> {0}\n", handle_message(msg)));
            };
        }
        fn first<C: Container>(c: &C) -> Option<&C::Item> {
            c.get(0)
        }
        let users = <[_]>::into_vec(::alloc::boxed::box_new([u]));
        {
            ::std::io::_print(
                format_args!(
                    "first user? {0}\n",
                    first(&users).map(|u| u.name.clone()).unwrap_or_default(),
                ),
            );
        };
        let tid = Tagged(12345678901234567890u128, "txn");
        {
            ::std::io::_print(format_args!("tagged = {0} ({1})\n", tid.0, tid.1));
        };
        if sum < 0 {
            ::core::panicking::panic("internal error: entered unreachable code")
        }
    }
}
