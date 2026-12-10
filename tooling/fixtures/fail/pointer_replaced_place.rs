//@ backend: typescript
// TypeScript holds a place as the value in it, and an object as that object, so a pointer to a
// place the function gives a new value whole, or to a part of one, cannot follow it there.

pub struct Node {
    pub value: u32,
}

pub fn object() -> u32 {
    let mut node = Node { value: 1 };
    let at = &raw const node;
    //~^ ERROR rydshift: a raw pointer to a place this function gives a new value whole while the pointer may live, which TypeScript holds as the value the pointer was made of
    node = Node { value: 2 };
    // SAFETY: `at` points at `node`, which is alive.
    unsafe { (*at).value + node.value }
}

pub fn part() -> u32 {
    let mut pair = (1, 2);
    let first = &raw const pair.0;
    //~^ ERROR rydshift: a raw pointer to a place this function gives a new value whole while the pointer may live, which TypeScript holds as the value the pointer was made of
    pair = (3, 4);
    // SAFETY: `first` points at a field of `pair`, which is alive.
    unsafe { *first + pair.1 }
}

pub fn closure() -> u32 {
    let mut node = Node { value: 1 };
    let at = &raw const node;
    //~^ ERROR rydshift: a raw pointer to a place this function gives a new value whole while the pointer may live, which TypeScript holds as the value the pointer was made of
    let mut replace = || node = Node { value: 3 };
    replace();
    // SAFETY: `at` points at `node`, which is alive.
    unsafe { (*at).value }
}
