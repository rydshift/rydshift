//! A provided method generic over a bound whose associated type its signature names, through an
//! impl that takes the default: called on the type, and through a bound of generic code, which
//! reaches it through the impl's record, at sources whose errors differ.

use std::fmt::Debug;

pub trait Source {
    type Error: Debug;

    fn next_byte(&mut self) -> Result<u8, Self::Error>;
}

pub trait Readable: Sized {
    fn from_byte(byte: u8) -> Self;

    fn read_from<Read: Source>(source: &mut Read) -> Result<Self, Read::Error> {
        source.next_byte().map(Self::from_byte)
    }

    fn read_pair<Read: Source>(source: &mut Read) -> Result<(Self, Self), Read::Error> {
        Ok((Self::read_from(source)?, Self::read_from(source)?))
    }
}

pub struct Bytes(pub Vec<u8>);

#[derive(Debug)]
pub struct Ended;

impl Source for Bytes {
    type Error = Ended;

    fn next_byte(&mut self) -> Result<u8, Ended> {
        if self.0.is_empty() {
            Err(Ended)
        } else {
            Ok(self.0.remove(0))
        }
    }
}

pub struct Counted(pub u8);

impl Source for Counted {
    type Error = String;

    fn next_byte(&mut self) -> Result<u8, String> {
        match self.0.checked_sub(1) {
            Some(left) => {
                self.0 = left;
                Ok(b'a'.saturating_add(left))
            }
            None => Err(String::from("counted out")),
        }
    }
}

#[derive(Debug)]
pub struct Letter(pub char);

impl Readable for Letter {
    fn from_byte(byte: u8) -> Self {
        Letter(char::from(byte))
    }
}

fn read_through<Value: Readable, Read: Source>(
    source: &mut Read,
) -> Result<(Value, Value), Read::Error> {
    Value::read_pair(source)
}

pub fn main() {
    let mut bytes = Bytes(b"xyz".to_vec());
    println!("{:?}", Letter::read_from(&mut bytes).map(|letter| letter.0));
    println!("{:?}", Letter::read_pair(&mut bytes));
    println!(
        "{:?}",
        read_through::<Letter, _>(&mut Bytes(b"pq".to_vec()))
    );
    let mut counted = Counted(3);
    println!("{:?}", read_through::<Letter, _>(&mut counted));
    println!("{:?}", read_through::<Letter, _>(&mut counted));
}
