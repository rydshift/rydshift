pub struct Runner<Call> {
    pub call: Call,
}

impl<Call: FnMut(u8) -> u8> Runner<Call> {
    pub fn run(&mut self) -> Option<u8> {
        Some(1).map(&mut self.call)
    }
}

pub fn twice<Call: Fn(u8) -> u8>(call: Call) -> u8 {
    call(1) + Some(2).map(call).unwrap_or(0)
}
