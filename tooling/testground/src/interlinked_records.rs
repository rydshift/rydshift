//! Covers: fixtures::trait_families.
//! A family of traits whose generic methods are bounded on one another, as serde's encoders and
//! what they encode are, declared in a module of their own: an encoder whose result is bound by
//! a trait of the family, records walked by a visitor that encodes each field, a tag that is a
//! supertrait's, and that supertrait's objects, handed as `dyn` and through a bound that may be
//! unsized. Each record type is written once, where its trait is.

mod family {
    pub trait Encoder {
        type Done: Report;
        fn number(&mut self, value: u32) -> Self::Done;
        fn record<F: Fields + ?Sized>(&mut self, name: &str, fields: &F) -> Self::Done;
        fn tagged<T: Tag, E: Encode + ?Sized>(&mut self, tag: &T, inner: &E) -> Self::Done;
    }

    pub trait Encode {
        fn encode<E: Encoder>(&self, encoder: &mut E) -> E::Done;
    }

    pub trait Fields {
        fn each<V: Visitor>(&self, visitor: &mut V);
    }

    pub trait Visitor {
        fn field<E: Encode + ?Sized>(&mut self, name: &str, value: &E);
    }

    pub trait Tag: Report {
        fn label<E: Encoder>(&self, encoder: &mut E) -> String;
    }

    pub trait Report {
        fn report(&self) -> String;
        fn weight(&self) -> u32;
        fn visited<V: Visitor>(&self, visitor: &mut V)
        where
            Self: Sized,
        {
            visitor.field("weight", &self.weight());
        }
    }
}

use family::{Encode, Encoder, Fields, Report, Tag, Visitor};

struct Line(String);

impl Report for Line {
    fn report(&self) -> String {
        self.0.clone()
    }
    fn weight(&self) -> u32 {
        u32::try_from(self.0.len()).unwrap_or(u32::MAX)
    }
}

struct Total(u32);

impl Report for Total {
    fn report(&self) -> String {
        format!("{} values", self.0)
    }
    fn weight(&self) -> u32 {
        self.0
    }
}

struct Text;

impl Encoder for Text {
    type Done = Line;
    fn number(&mut self, value: u32) -> Line {
        Line(value.to_string())
    }
    fn record<F: Fields + ?Sized>(&mut self, name: &str, fields: &F) -> Line {
        let mut writer = Writer {
            encoder: self,
            parts: Vec::new(),
        };
        fields.each(&mut writer);
        Line(format!("{name} {{ {} }}", writer.parts.join(", ")))
    }
    fn tagged<T: Tag, E: Encode + ?Sized>(&mut self, tag: &T, inner: &E) -> Line {
        let label = tag.label(self);
        Line(format!("{label}({})", inner.encode(self).report()))
    }
}

struct Writer<'a, E: Encoder> {
    encoder: &'a mut E,
    parts: Vec<String>,
}

impl<E: Encoder> Visitor for Writer<'_, E> {
    fn field<V: Encode + ?Sized>(&mut self, name: &str, value: &V) {
        let done = value.encode(&mut *self.encoder);
        self.parts.push(format!("{name}: {}", done.report()));
    }
}

struct Count;

impl Encoder for Count {
    type Done = Total;
    fn number(&mut self, _value: u32) -> Total {
        Total(1)
    }
    fn record<F: Fields + ?Sized>(&mut self, _name: &str, fields: &F) -> Total {
        let mut tally = Tally {
            encoder: self,
            total: 0,
        };
        fields.each(&mut tally);
        Total(tally.total)
    }
    fn tagged<T: Tag, E: Encode + ?Sized>(&mut self, tag: &T, inner: &E) -> Total {
        Total(tag.weight().saturating_add(inner.encode(self).weight()))
    }
}

struct Tally<'a, E: Encoder> {
    encoder: &'a mut E,
    total: u32,
}

impl<E: Encoder> Visitor for Tally<'_, E> {
    fn field<V: Encode + ?Sized>(&mut self, _name: &str, value: &V) {
        let weight = value.encode(&mut *self.encoder).weight();
        self.total = self.total.saturating_add(weight);
    }
}

impl Encode for u32 {
    fn encode<E: Encoder>(&self, encoder: &mut E) -> E::Done {
        encoder.number(*self)
    }
}

struct Point {
    x: u32,
    y: u32,
}

impl Fields for Point {
    fn each<V: Visitor>(&self, visitor: &mut V) {
        visitor.field("x", &self.x);
        visitor.field("y", &self.y);
    }
}

impl Encode for Point {
    fn encode<E: Encoder>(&self, encoder: &mut E) -> E::Done {
        encoder.record("Point", self)
    }
}

struct Kind(&'static str);

impl Report for Kind {
    fn report(&self) -> String {
        self.0.to_string()
    }
    fn weight(&self) -> u32 {
        1
    }
}

impl Tag for Kind {
    fn label<E: Encoder>(&self, encoder: &mut E) -> String {
        format!("{}#{}", self.0, encoder.number(self.weight()).report())
    }
}

struct Tagged<T>(Kind, T);

impl<T: Encode> Encode for Tagged<T> {
    fn encode<E: Encoder>(&self, encoder: &mut E) -> E::Done {
        encoder.tagged(&self.0, &self.1)
    }
}

fn written<V: Encode + ?Sized, E: Encoder>(value: &V, encoder: &mut E) -> String {
    value.encode(encoder).report()
}

fn reports(items: &[&dyn Report]) -> Vec<String> {
    items.iter().map(|item| item.report()).collect()
}

fn weighed<R: Report + ?Sized>(item: &R) -> u32 {
    item.weight()
}

pub fn main() {
    let point = Point { x: 3, y: 4 };
    println!("{}", written(&point, &mut Text));
    println!("{}", written(&point, &mut Count));
    let tagged = Tagged(Kind("pair"), Point { x: 1, y: 2 });
    println!("{}", written(&tagged, &mut Text));
    println!("{}", written(&tagged, &mut Count));
    let nested = Tagged(Kind("outer"), Tagged(Kind("inner"), 7_u32));
    println!("{}", written(&nested, &mut Text));
    println!("{}", written(&nested, &mut Count));
    let line = Line("seven".to_string());
    let total = Total(9);
    println!("{:?}", reports(&[&line, &total, &Kind("kind")]));
    let object: &dyn Report = &total;
    println!("{} {}", weighed(&line), weighed(object));
    let mut text = Text;
    let mut writer = Writer {
        encoder: &mut text,
        parts: Vec::new(),
    };
    line.visited(&mut writer);
    total.visited(&mut writer);
    println!("{}", writer.parts.join("; "));
}
