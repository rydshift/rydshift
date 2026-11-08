//! Covers: fixtures::float_formatting, fixtures::std_formatters, fixtures::escape_display,
//! fixtures::fieldless_enum_debug.
//! What a formatter writes: floats of every magnitude, sign and special value in each spec, `f32`
//! beside `f64`, casts and rounding into text; a formatter's own flags read back, `write_char`,
//! `pad_integral` with its prefix, `Write` of a `String`, `Arguments::as_str`; `escape_debug` of a
//! char and of text written part way through, cloned; fieldless enums' derived `Debug`.

use std::fmt::{self, Display, Formatter, Write};

struct Flags;

impl Display for Flags {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "fill={:?} align={} width={:?} precision={:?} plus={} minus={} zero={} alt={}",
            formatter.fill(),
            match formatter.align() {
                Some(fmt::Alignment::Left) => "left",
                Some(fmt::Alignment::Right) => "right",
                Some(fmt::Alignment::Center) => "center",
                None => "none",
            },
            formatter.width(),
            formatter.precision(),
            formatter.sign_plus(),
            formatter.sign_minus(),
            formatter.sign_aware_zero_pad(),
            formatter.alternate(),
        )
    }
}

struct Letters;

impl Display for Letters {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_char('a')?;
        formatter.write_str("bc")?;
        formatter.write_char('d')
    }
}

struct Number(i64);

impl Display for Number {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let digits = self.0.unsigned_abs().to_string();
        formatter.pad_integral(self.0 >= 0, "0x", &digits)
    }
}

#[derive(Clone, Copy, Debug)]
enum Pair {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug)]
enum Weekday {
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

#[derive(Clone, Copy, Debug)]
enum Named {
    Ä,
    Ünïcode,
    Ascii,
}

fn floats() {
    let values: [f64; 14] = [
        0.0,
        -0.0,
        1.0,
        0.1 + 0.2,
        1e15,
        1e16,
        1e21,
        1.5e300,
        1e-5,
        1e-7,
        1.234e-10,
        f64::MAX,
        f64::MIN_POSITIVE,
        123_456_789.123_456_79,
    ];
    for value in values {
        println!("{value} | {value:?} | {value:e} | {value:.3} | {value:10.2}|");
    }
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        println!("{value} | {value:?} | {value:.2} | {value:>8}|");
    }
    for value in [0.1_f32, 1e10, 1e-8, 16777217.0, f32::MAX, 3.4028235e38] {
        println!("{value} | {value:?} | {value:e}");
    }
    println!(
        "{} {} {} {:?} {:?} {:?}",
        1.0e7_f64, 12345678.0_f64, 0.000001_f64, 1.0e7_f64, 1.0e16_f64, 0.00001_f64
    );
    println!(
        "{:+} {:+.1} {:08.3} {:+08.2}",
        2.5_f64, -0.04_f64, -3.24159_f64, 7.0_f64
    );
    println!(
        "{} {:?}",
        255.0_f64 as u8 as f32 / 3.0,
        (
            1.0_f64 / 3.0,
            2.0_f32 / 3.0,
            1e100_f64.sqrt(),
            (-1.0_f64).sqrt().is_nan()
        )
    );
    println!(
        "{} {} {}",
        9007199254740993_i64 as f64,
        u64::MAX as f64,
        i128::MAX as f32
    );
    println!(
        "{} {} {} {} {} {}",
        2.5_f64.round(),
        -2.5_f64.round(),
        0.5_f64.round(),
        7.9_f64.trunc(),
        -7.9_f64.floor(),
        7.1_f64.ceil()
    );
    println!(
        "{:?} {:?} {:?} {:?} {:?}",
        "1e3".parse::<f64>(),
        ".5".parse::<f64>(),
        "inf".parse::<f64>(),
        "NaN".parse::<f64>().map(f64::is_nan),
        "1_0".parse::<f64>().is_err()
    );
}

fn formatter_state() -> fmt::Result {
    println!("{Flags}");
    println!("{Flags:*<+#08.3}");
    println!("{Flags:^-9}");
    println!("[{Letters}] [{Letters:>6}]");
    println!(
        "[{}] [{:+}] [{:#}] [{:08}] [{:<#8}]",
        Number(42),
        Number(42),
        Number(-42),
        Number(-42),
        Number(7)
    );
    let mut text = String::new();
    write!(text, "{}-{}", 1, 2)?;
    text.write_str("!")?;
    text.write_char('?')?;
    writeln!(text, " done")?;
    print!("{text}");
    println!(
        "{:?} {:?}",
        format_args!("plain").as_str(),
        format_args!("{}", 1).as_str()
    );
    Ok(())
}

fn escapes() {
    println!(
        "{} {} {}",
        '\n'.escape_debug(),
        'é'.escape_debug(),
        '\u{301}'.escape_debug()
    );
    println!("[{:>6}] [{:>6}]", 'q'.escape_debug(), '\t'.escape_debug());
    let mut literal = 'a'.escape_debug();
    println!("{:?} [{literal}] {:?}", literal.next(), literal.size_hint());
    println!("{:?} [{literal}]", literal.next());
    let mut escaped = '"'.escape_debug();
    println!("{:?} [{escaped}] {:?}", escaped.next(), escaped.size_hint());
    let copy = escaped.clone();
    println!("{:?} [{escaped}] [{copy}]", escaped.next());
    let mut text = "a\"b\n\u{7f}".escape_debug();
    println!("{text} {:?}", text.size_hint());
    text.next();
    text.next();
    println!("[{text}] {:?}", text.size_hint());
    let rest = text.clone();
    println!(
        "{:?} [{rest}] {:?} [{:>9}]",
        text.collect::<String>(),
        rest.size_hint(),
        "x\ty".escape_debug()
    );
}

fn enums() {
    println!("{:?} {:?}", Pair::Left, Pair::Right);
    for day in [
        Weekday::Sunday,
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
    ] {
        println!("{day:?} [{day:>12?}] [{day:<12?}]");
    }
    println!("{:?} {:?} {:?}", Named::Ä, Named::Ünïcode, Named::Ascii);
    println!("{:#?}", (Weekday::Friday, Pair::Left));
}

pub fn main() {
    floats();
    if let Err(error) = formatter_state() {
        println!("unexpected {error}");
    }
    escapes();
    enums();
}
