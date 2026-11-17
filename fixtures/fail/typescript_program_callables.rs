//@ backend: typescript
#![feature(fn_traits, unboxed_closures)]
// A value of the program's that implements a function trait, handed to or given back by generic
// code that takes it as a function inside a `BufWriter`, which writes through what it was made
// with, so nothing turns it in place.

pub struct Sink {
    pub step: u32,
}

impl std::io::Write for Sink {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl FnOnce<(u32,)> for Sink {
    type Output = u32;

    extern "rust-call" fn call_once(self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

impl FnMut<(u32,)> for Sink {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

impl Fn<(u32,)> for Sink {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

fn buffered<F: Fn(u32) -> u32 + std::io::Write>(sink: F) -> std::io::BufWriter<F> {
    std::io::BufWriter::new(sink)
}

pub fn given_back_writer() -> u32 {
    let writer = buffered(Sink { step: 1 });
    //~^ ERROR rydshift: a value of the program's that implements a function trait, given back by generic code that takes it as a function inside what no conversion of it is written of
    writer.get_ref().step
}

fn applied<F: Fn(u32) -> u32 + std::io::Write>(writer: std::io::BufWriter<F>) -> u32 {
    (writer.get_ref())(1)
}

pub fn handed_writer() -> u32 {
    applied(std::io::BufWriter::new(Sink { step: 2 }))
    //~^ ERROR rydshift: a value of the program's that implements a function trait, handed to generic code that takes it as a function inside what no conversion of it is written of
}
