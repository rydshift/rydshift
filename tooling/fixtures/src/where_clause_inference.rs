//! A call whose type argument a higher-ranked where clause of its caller settles, before its
//! argument derefs to it: stable Rust's trait solver infers it so, which the next solver does not.

use std::sync::Arc;

trait Batch {
    type Element<'a>
    where
        Self: 'a;
    fn element(&self) -> Self::Element<'_>;
}

trait SetElement<T> {
    fn set_element(&self, element: T) -> u64;
}

struct Rows(u64);

impl Batch for Rows {
    type Element<'a> = &'a u64;
    fn element(&self) -> &u64 {
        &self.0
    }
}

struct Sum(u64);

impl<'a> SetElement<&'a u64> for Sum {
    fn set_element(&self, element: &'a u64) -> u64 {
        self.0 + *element
    }
}

fn set_chunk<B, DP>(provider: &DP, batch: &B) -> u64
where
    B: Batch,
    DP: for<'a> SetElement<B::Element<'a>>,
{
    provider.set_element(batch.element())
}

// The where clause settles `set_chunk`'s `B` as this function's, so `&shared` derefs to it.
fn set_elements<B, DP>(provider: &DP, batch: &Arc<B>) -> u64
where
    B: Batch,
    DP: for<'a> SetElement<B::Element<'a>>,
{
    let shared = batch.clone();
    set_chunk(provider, &shared)
}

pub fn main() {
    println!("{}", set_elements::<Rows, Sum>(&Sum(2), &Arc::new(Rows(7))));
    println!(
        "{}",
        set_elements::<Rows, Sum>(&Sum(40), &Arc::new(Rows(2)))
    );
}
