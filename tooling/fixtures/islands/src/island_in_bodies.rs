//! Island functions, methods and the types they take, give and keep declared in a function's body:
//! each export, codec and drop is written among the items of the block that declares it, where the
//! block's items see each other.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: the pointer is to a local that is alive.
        let _ = unsafe { pointer.read() };
    };
}

#[expect(
    clippy::drop_non_drop,
    reason = "the fixture ends what the island holds at an explicit drop, where its output says it ends"
)]
pub fn main() {
    #[derive(Debug)]
    struct Reading {
        label: String,
        value: u32,
    }

    fn doubled(reading: Reading) -> Reading {
        set_aside!();
        Reading {
            label: format!("{}!", reading.label),
            value: reading.value.wrapping_mul(2),
        }
    }

    println!(
        "{:?}",
        doubled(Reading {
            label: "first".to_owned(),
            value: 21,
        })
    );

    #[derive(Debug)]
    struct Counter {
        count: u32,
    }

    impl Counter {
        fn bumped(&mut self) -> u32 {
            set_aside!();
            self.count = self.count.wrapping_add(1);
            self.count
        }
    }

    let mut counter = Counter { count: 4 };
    println!("{} {} {counter:?}", counter.bumped(), counter.bumped());

    // Its address stays in the island, so its values do too.
    struct Spelled {
        start: *const u8,
        length: usize,
    }

    fn spelled(text: &'static str) -> Spelled {
        set_aside!();
        Spelled {
            start: text.as_ptr(),
            length: text.len(),
        }
    }

    fn length(spelled: &Spelled) -> usize {
        set_aside!();
        let _ = spelled.start;
        spelled.length
    }

    let held = spelled("eleven long");
    println!("{}", length(&held));
    drop(held);

    let summed = {
        fn sum(values: &[u64]) -> u64 {
            set_aside!();
            values.iter().sum()
        }
        sum(&[1, 2, 3])
    };
    println!("{summed}");
}
