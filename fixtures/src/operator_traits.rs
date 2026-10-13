use std::ops::{
    Add, AddAssign, BitAnd, BitOr, BitXor, BitXorAssign, Div, DivAssign, Mul, MulAssign, Neg, Not,
    Rem, Shl, Shr, Sub, SubAssign,
};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Vector {
    x: i32,
    y: i32,
}

impl Add for Vector {
    type Output = Vector;
    fn add(self, other: Vector) -> Vector {
        Vector {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Vector {
    type Output = Vector;
    fn sub(self, other: Vector) -> Vector {
        Vector {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl Mul<i32> for Vector {
    type Output = Vector;
    fn mul(self, scale: i32) -> Vector {
        Vector {
            x: self.x * scale,
            y: self.y * scale,
        }
    }
}

impl Div<i32> for Vector {
    type Output = Vector;
    fn div(self, scale: i32) -> Vector {
        Vector {
            x: self.x / scale,
            y: self.y / scale,
        }
    }
}

impl Rem<i32> for Vector {
    type Output = Vector;
    fn rem(self, modulus: i32) -> Vector {
        Vector {
            x: self.x % modulus,
            y: self.y % modulus,
        }
    }
}

impl Neg for Vector {
    type Output = Vector;
    fn neg(self) -> Vector {
        Vector {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl SubAssign for Vector {
    fn sub_assign(&mut self, other: Vector) {
        self.x -= other.x;
        self.y -= other.y;
    }
}

impl MulAssign<i32> for Vector {
    fn mul_assign(&mut self, scale: i32) {
        self.x *= scale;
        self.y *= scale;
    }
}

impl DivAssign<i32> for Vector {
    fn div_assign(&mut self, scale: i32) {
        self.x /= scale;
        self.y /= scale;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Flags(u8);

impl BitAnd for Flags {
    type Output = Flags;
    fn bitand(self, other: Flags) -> Flags {
        Flags(self.0 & other.0)
    }
}

impl BitOr for Flags {
    type Output = Flags;
    fn bitor(self, other: Flags) -> Flags {
        Flags(self.0 | other.0)
    }
}

impl BitXor for Flags {
    type Output = Flags;
    fn bitxor(self, other: Flags) -> Flags {
        Flags(self.0 ^ other.0)
    }
}

impl Not for Flags {
    type Output = Flags;
    fn not(self) -> Flags {
        Flags(!self.0)
    }
}

impl Shl<u32> for Flags {
    type Output = Flags;
    fn shl(self, amount: u32) -> Flags {
        Flags(self.0 << amount)
    }
}

impl Shr<u32> for Flags {
    type Output = Flags;
    fn shr(self, amount: u32) -> Flags {
        Flags(self.0 >> amount)
    }
}

impl BitXorAssign for Flags {
    fn bitxor_assign(&mut self, other: Flags) {
        self.0 ^= other.0;
    }
}

fn difference<T: Sub<Output = T>>(left: T, right: T) -> T {
    left - right
}

fn quotient<T: Div<Output = T> + Rem<Output = T> + Copy>(left: T, right: T) -> (T, T) {
    (left / right, left % right)
}

fn masked<T: BitAnd<Output = T> + BitOr<Output = T> + BitXor<Output = T> + Copy>(
    left: T,
    right: T,
) -> (T, T, T) {
    (left & right, left | right, left ^ right)
}

fn shifted<T: Shl<u32, Output = T> + Shr<u32, Output = T> + Copy>(value: T) -> (T, T) {
    (value << 2, value >> 1)
}

fn inverted<T: Not<Output = T>>(value: T) -> T {
    !value
}

fn negated<T: Neg<Output = T>>(value: T) -> T {
    -value
}

fn accumulate<T: AddAssign + SubAssign + MulAssign + Copy>(start: T, step: T) -> T {
    let mut total = start;
    total += step;
    total *= step;
    total -= start;
    total
}

pub fn main() {
    let a = Vector { x: 7, y: -4 };
    let b = Vector { x: 2, y: 3 };
    println!("{:?} {:?} {:?}", a + b, a - b, -a);
    println!("{:?} {:?} {:?}", a * 3, a / 2, a % 3);
    let mut c = a;
    c -= b;
    c *= 4;
    c /= 3;
    println!("{c:?}");
    let low = Flags(0b0011);
    let high = Flags(0b0110);
    println!(
        "{:?} {:?} {:?} {:?}",
        low & high,
        low | high,
        low ^ high,
        !low
    );
    println!("{:?} {:?}", low << 2, high >> 1);
    let mut toggled = low;
    toggled ^= high;
    println!("{toggled:?}");
    println!(
        "{} {:?} {:?}",
        difference(9, 4),
        difference(a, b),
        difference(2.5, 1.0)
    );
    println!("{:?} {:?}", quotient(17, 5), quotient(7.5, 2.0));
    println!("{:?} {:?}", masked(0b1100u8, 0b1010u8), masked(low, high));
    println!("{:?} {:?}", shifted(5u32), shifted(high));
    println!(
        "{} {} {:?}",
        inverted(0b1010u8),
        inverted(true),
        inverted(low)
    );
    println!("{} {} {:?}", negated(4), negated(-2.5), negated(a));
    println!("{} {}", accumulate(3, 4), accumulate(1.5, 2.0));
}
