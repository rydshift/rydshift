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

pub fn main() {
    println!("{}", Flags);
    println!("{:*<+#08.3}", Flags);
    println!("{:^-9}", Flags);
    println!("[{}] [{:>6}]", Letters, Letters);
    println!(
        "[{}] [{:+}] [{:#}] [{:08}] [{:<#8}]",
        Number(42),
        Number(42),
        Number(-42),
        Number(-42),
        Number(7)
    );
    let mut text = String::new();
    write!(text, "{}-{}", 1, 2).unwrap();
    text.write_str("!").unwrap();
    text.write_char('?').unwrap();
    writeln!(text, " done").unwrap();
    print!("{text}");
    println!(
        "{:?} {:?}",
        format_args!("plain").as_str(),
        format_args!("{}", 1).as_str()
    );
}
