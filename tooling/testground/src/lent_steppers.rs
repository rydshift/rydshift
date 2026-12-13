//! Iterators, hashers, futures and seekers held by value in a type generic over them, which lends
//! each by `&mut` to its trait, to other generic code and to a type that holds the borrow.

use std::collections::hash_map::DefaultHasher;
use std::future::Future;
use std::hash::{BuildHasher, BuildHasherDefault, Hash, Hasher};
use std::io::{Cursor, Seek, SeekFrom};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

/// A hasher of the program's, which counts in a number.
#[derive(Default, Clone)]
struct Summed {
    sum: u64,
}

impl Hasher for Summed {
    fn finish(&self) -> u64 {
        self.sum
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.sum = self.sum.wrapping_mul(31).wrapping_add(u64::from(*byte));
        }
    }
}

struct Hashed<H> {
    hasher: H,
}

impl<H: Hasher> Hashed<H> {
    fn put(&mut self, value: u32) -> u64 {
        self.hasher.write_u32(value);
        value.hash(&mut self.hasher);
        ("text", value).hash(&mut self.hasher);
        self.hasher.finish()
    }

    fn relayed(&mut self) -> u64 {
        let mut inner = Hashed {
            hasher: &mut self.hasher,
        };
        inner.put(3);
        let mut twice = Hashed {
            hasher: &mut inner.hasher,
        };
        twice.put(4)
    }
}

struct Walk<I> {
    items: I,
}

impl<I: Iterator<Item = u32>> Walk<I> {
    fn two(&mut self) -> (Option<u32>, Option<u32>) {
        (self.items.next(), self.items.next())
    }

    fn relayed(&mut self) -> (Option<u32>, Option<u32>) {
        let mut inner = Walk {
            items: &mut self.items,
        };
        inner.two();
        Walk {
            items: &mut inner.items,
        }
        .two()
    }

    fn by_ref(&mut self) -> Vec<u32> {
        self.items.by_ref().take(2).collect()
    }
}

struct Ends<I> {
    items: I,
}

impl<I: DoubleEndedIterator<Item = u32> + ExactSizeIterator> Ends<I> {
    fn both(&mut self) -> (Option<u32>, Option<u32>, usize) {
        (self.items.next_back(), self.items.next(), self.items.len())
    }

    fn relayed(&mut self) -> (Option<u32>, Option<u32>, usize) {
        let mut inner = Ends {
            items: &mut self.items,
        };
        Ends {
            items: &mut inner.items,
        }
        .both()
    }
}

struct Sought<S> {
    place: S,
}

impl<S: Seek> Sought<S> {
    fn to(&mut self, at: u64) -> std::io::Result<u64> {
        self.place.seek(SeekFrom::Start(at))?;
        self.place.stream_position()
    }

    fn relayed(&mut self) -> std::io::Result<u64> {
        let mut inner = Sought {
            place: &mut self.place,
        };
        Sought {
            place: &mut inner.place,
        }
        .to(2)
    }
}

/// A future that is ready once it has been polled as often as it counts.
struct Counted {
    left: u32,
}

impl Future for Counted {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<u32> {
        if self.left == 0 {
            return Poll::Ready(7);
        }
        self.left -= 1;
        Poll::Pending
    }
}

struct Polled<F> {
    future: F,
}

impl<F: Future<Output = u32> + Unpin> Polled<F> {
    fn once(&mut self) -> Poll<u32> {
        let mut context = Context::from_waker(Waker::noop());
        Pin::new(&mut self.future).poll(&mut context)
    }

    fn relayed(&mut self) -> Poll<u32> {
        let mut inner = Polled {
            future: &mut self.future,
        };
        Polled {
            future: &mut inner.future,
        }
        .once()
    }
}

struct Summing<E> {
    sum: E,
}

impl<E: Extend<u32>> Summing<E> {
    fn add(&mut self) {
        self.sum.extend([1, 2]);
        self.sum.extend(Some(3));
    }
}

struct Called<F> {
    call: F,
}

impl<F: FnMut(u32) -> u32> Called<F> {
    fn twice(&mut self) -> u32 {
        (self.call)(1) + (self.call)(2)
    }

    fn relayed(&mut self) -> u32 {
        let mut inner = Called {
            call: &mut self.call,
        };
        Called {
            call: &mut inner.call,
        }
        .twice()
    }
}

pub fn main() {
    let mut summed = Hashed {
        hasher: Summed::default(),
    };
    println!("{} {}", summed.put(1), summed.relayed());
    let mut held = Summed::default();
    let mut lent = Hashed { hasher: &mut held };
    println!("{} {}", lent.put(1), lent.relayed());
    println!("{}", held.finish());
    let mut standard = Hashed {
        hasher: DefaultHasher::new(),
    };
    let first = (standard.put(1), standard.relayed());
    let mut own = DefaultHasher::new();
    let mut lent = Hashed { hasher: &mut own };
    println!("{}", first == (lent.put(1), lent.relayed()));
    println!("{}", own.finish() == first.1);
    let mut boxed: Hashed<Box<dyn Hasher>> = Hashed {
        hasher: Box::new(Summed::default()),
    };
    println!("{} {}", boxed.put(1), boxed.relayed());
    let mut built = Hashed {
        hasher: BuildHasherDefault::<Summed>::default().build_hasher(),
    };
    println!("{}", built.put(9));
    let mut object: Summed = Summed::default();
    let mut dynamic: Hashed<&mut dyn Hasher> = Hashed {
        hasher: &mut object,
    };
    println!("{} {}", dynamic.put(1), dynamic.relayed());

    let mut range = Walk { items: 0..20 };
    println!(
        "{:?} {:?} {:?}",
        range.two(),
        range.relayed(),
        range.by_ref()
    );
    let mut items = vec![1, 2, 3, 4, 5, 6, 7, 8, 9].into_iter();
    let mut lent = Walk { items: &mut items };
    println!("{:?} {:?} {:?}", lent.two(), lent.relayed(), lent.by_ref());
    println!("{:?}", items.next());
    let mut boxed: Walk<Box<dyn Iterator<Item = u32>>> = Walk {
        items: Box::new((0..20).map(|item| item * 2)),
    };
    println!(
        "{:?} {:?} {:?}",
        boxed.two(),
        boxed.relayed(),
        boxed.by_ref()
    );
    let mut ends = Ends {
        items: vec![1, 2, 3, 4, 5, 6].into_iter(),
    };
    println!("{:?} {:?}", ends.both(), ends.relayed());

    let mut sought = Sought {
        place: Cursor::new(vec![1_u8, 2, 3, 4]),
    };
    println!("{:?} {:?}", sought.to(3).ok(), sought.relayed().ok());
    let mut cursor = Cursor::new([1_u8, 2, 3]);
    let mut lent = Sought { place: &mut cursor };
    println!("{:?} {:?}", lent.to(1).ok(), lent.relayed().ok());
    println!("{}", cursor.position());

    let mut polled = Polled {
        future: Counted { left: 2 },
    };
    println!(
        "{:?} {:?} {:?}",
        polled.once(),
        polled.relayed(),
        polled.once()
    );
    let mut counted = Counted { left: 1 };
    let mut lent = Polled {
        future: &mut counted,
    };
    println!("{:?} {:?}", lent.once(), lent.relayed());
    let mut boxed = Polled {
        future: Box::pin(async { 5_u32 }),
    };
    println!("{:?}", boxed.relayed());
    let mut ready = Polled {
        future: std::future::ready(6_u32),
    };
    println!("{:?}", ready.relayed());
    let mut object: Polled<Pin<Box<dyn Future<Output = u32>>>> = Polled {
        future: Box::pin(Counted { left: 1 }),
    };
    println!("{:?} {:?}", object.once(), object.relayed());

    let mut summing = Summing { sum: Vec::new() };
    summing.add();
    println!("{:?}", summing.sum);

    let mut total = 0;
    let mut called = Called {
        call: |by: u32| {
            total += by;
            total
        },
    };
    println!("{} {}", called.twice(), called.relayed());
    let mut boxed: Called<Box<dyn FnMut(u32) -> u32>> = Called {
        call: Box::new(move |by| {
            total += by;
            total
        }),
    };
    println!("{} {}", boxed.twice(), boxed.relayed());
}
