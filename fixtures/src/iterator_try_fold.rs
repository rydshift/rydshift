//! An iterator's short-circuiting defaults dispatch through its own `try_fold` override, and
//! what folds a double-ended one from the back through its own `rfold` and `try_rfold`.

struct Values(u32);

impl Iterator for Values {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        println!("next {}", self.0);
        if self.0 == 0 {
            return None;
        }
        let value = self.0;
        self.0 -= 1;
        Some(value)
    }

    fn try_fold<Accumulated, Folder, Result>(
        &mut self,
        initial: Accumulated,
        _folder: Folder,
    ) -> Result
    where
        Folder: FnMut(Accumulated, Self::Item) -> Result,
        Result: std::ops::Try<Output = Accumulated>,
    {
        println!("own try_fold {}", self.0);
        Result::from_output(initial)
    }
}

pub fn main() {
    let mut any = Values(3);
    println!("any {}", any.any(|value| value == 2));
    println!("any left {:?}", any.next());

    let mut found = Values(4);
    println!("find {:?}", found.find(|value| *value == 2));
    println!("find left {:?}", found.next());
    from_the_back();
}
/// Steps from both ends, writing its own `rfold` and `try_rfold`, which what folds it from the
/// back dispatches through.
struct Ends {
    front: u32,
    back: u32,
}

impl Iterator for Ends {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        (self.front < self.back).then(|| {
            self.front = self.front.saturating_add(1);
            self.front
        })
    }
}

impl DoubleEndedIterator for Ends {
    fn next_back(&mut self) -> Option<u32> {
        (self.front < self.back).then(|| {
            let back = self.back;
            self.back = self.back.saturating_sub(1);
            back
        })
    }

    fn rfold<B, F>(mut self, init: B, mut f: F) -> B
    where
        F: FnMut(B, u32) -> B,
    {
        println!("own rfold");
        let mut accumulated = init;
        while let Some(value) = self.next_back() {
            accumulated = f(accumulated, value);
        }
        accumulated
    }

    fn try_rfold<B, F, R>(&mut self, init: B, _f: F) -> R
    where
        F: FnMut(B, u32) -> R,
        R: std::ops::Try<Output = B>,
    {
        println!("own try_rfold {}", self.back);
        R::from_output(init)
    }
}

fn from_the_back() {
    println!(
        "{}",
        Ends { front: 0, back: 4 }.rfold(0, |total, value| total * 10 + value)
    );
    println!("{:?}", Ends { front: 0, back: 4 }.rev().collect::<Vec<_>>());
    let mut ends = Ends { front: 0, back: 5 };
    println!(
        "{:?} {:?}",
        ends.rfind(|value| *value == 3),
        ends.next_back()
    );
    println!(
        "{}",
        Ends { front: 0, back: 3 }
            .rev()
            .fold(String::new(), |text, value| text + &value.to_string())
    );
}
