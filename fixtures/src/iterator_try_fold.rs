//! An iterator's short-circuiting defaults dispatch through its own `try_fold` override.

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
}
