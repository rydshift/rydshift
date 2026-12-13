//! Trait objects whose traits bound their parameters: two parameters of one type, a bound a
//! supertrait declares again, a bound that is the supertrait of another, and such a bound beside
//! an `IntoIterator` supertrait. Generic code holds what a bound of its own gives and what a
//! trait's own bound of the same type gives as one type.

use std::fmt::{Debug, Display};
use std::ops::Add;

/// Two parameters by one trait, which an object may give one type.
trait Pairs<First: Display, Second: Display> {
    fn pair(&self, first: First, second: Second) -> String;
}

struct Joined(&'static str);

impl<First: Display, Second: Display> Pairs<First, Second> for Joined {
    fn pair(&self, first: First, second: Second) -> String {
        format!("{first}{}{second}", self.0)
    }
}

/// What a supertrait asks of its parameter, which each subtrait asks again.
trait Pull<Source: Iterator> {
    fn pull(&mut self, source: &mut Source) -> Option<Source::Item>;
}

trait PullBack<Source: DoubleEndedIterator + Iterator>: Pull<Source> {
    fn pull_back(&mut self, source: &mut Source) -> Option<Source::Item>;

    fn pull_ends(&mut self, source: &mut Source) -> (Option<Source::Item>, Option<Source::Item>) {
        let front = self.pull(source);
        (front, self.pull_back(source))
    }
}

struct Tally {
    pulled: usize,
}

impl<Source: Iterator> Pull<Source> for Tally {
    fn pull(&mut self, source: &mut Source) -> Option<Source::Item> {
        self.pulled += 1;
        source.next()
    }
}

impl<Source: DoubleEndedIterator> PullBack<Source> for Tally {
    fn pull_back(&mut self, source: &mut Source) -> Option<Source::Item> {
        self.pulled += 1;
        source.next_back()
    }
}

/// Generic code that takes the object as an impl of its trait.
fn drained<Source, Puller>(puller: &mut Puller, mut source: Source) -> Vec<Source::Item>
where
    Source: DoubleEndedIterator,
    Puller: PullBack<Source> + ?Sized,
{
    let mut drained = Vec::new();
    loop {
        let (front, back) = puller.pull_ends(&mut source);
        if front.is_none() && back.is_none() {
            return drained;
        }
        drained.extend(front);
        drained.extend(back);
    }
}

fn paired<First, Second, Pair>(pair: &Pair, first: First, second: Second) -> String
where
    First: Display,
    Second: Display,
    Pair: Pairs<First, Second> + ?Sized,
{
    pair.pair(first, second)
}

/// A bound of a parameter beside what an `IntoIterator` supertrait makes.
trait Listed<Label: Debug>: IntoIterator<Item = u32, IntoIter = std::vec::IntoIter<u32>> {
    fn labelled(&self, label: Label) -> String;
}

struct Numbers(Vec<u32>);

impl IntoIterator for Numbers {
    type Item = u32;
    type IntoIter = std::vec::IntoIter<u32>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<Label: Debug> Listed<Label> for Numbers {
    fn labelled(&self, label: Label) -> String {
        format!("{label:?}: {:?}", self.0)
    }
}

fn labelled<Label: Debug, List: Listed<Label> + ?Sized>(list: &List, label: Label) -> String {
    list.labelled(label)
}

/// What is pulled at a type the bound names outright.
fn first_of<Puller: Pull<std::ops::Range<u32>>>(puller: &mut Puller) -> Option<u32> {
    let mut source = 7..9;
    puller.pull(&mut source)
}

/// What a trait's own bound computes, at a parameter and at a number.
trait Sums<Term: Add> {
    fn sum(&self, left: Term, right: Term) -> Term::Output;
}

impl<Term: Add<Term>> Sums<Term> for Joined {
    fn sum(&self, left: Term, right: Term) -> Term::Output {
        left + right
    }
}

fn summed<Term: Add, Summer: Sums<Term>>(summer: &Summer, left: Term, right: Term) -> Term::Output {
    summer.sum(left, right)
}

fn summed_words<Summer: Sums<u32>>(summer: &Summer) -> u32 {
    summer.sum(20, 22) + 1
}

/// A trait whose associated type is what another trait's bound is of.
trait Stocked {
    type Stock: Iterator;

    fn stock(&self) -> Self::Stock;

    fn taken<Puller: Pull<Self::Stock>>(
        &self,
        puller: &mut Puller,
    ) -> Option<<Self::Stock as Iterator>::Item> {
        puller.pull(&mut self.stock())
    }
}

impl Stocked for Joined {
    type Stock = std::str::Chars<'static>;

    fn stock(&self) -> Self::Stock {
        self.0.chars()
    }
}

fn restocked<Shop, Puller>(
    shop: &Shop,
    puller: &mut Puller,
) -> [Option<<Shop::Stock as Iterator>::Item>; 2]
where
    Shop: Stocked,
    Puller: Pull<Shop::Stock>,
{
    let mut stock = shop.stock();
    [puller.pull(&mut stock), shop.taken(puller)]
}

/// A method bound by what its type's own bound is of.
struct Held<Source>(Source);

impl<Source: Iterator> Held<Source> {
    fn pulled<Puller: Pull<Source>>(&mut self, puller: &mut Puller) -> Vec<Source::Item> {
        let mut pulled = Vec::new();
        pulled.extend(puller.pull(&mut self.0));
        pulled.extend(self.0.next());
        pulled
    }
}

pub fn main() {
    let alike: Box<dyn Pairs<u8, u8>> = Box::new(Joined("-"));
    println!("{} {}", alike.pair(1, 2), paired(alike.as_ref(), 3, 4));
    let unlike: &dyn Pairs<char, String> = &Joined("=");
    println!(
        "{} {}",
        unlike.pair('a', "b".to_owned()),
        paired(unlike, 'c', "d".to_owned())
    );

    let mut tally = Tally { pulled: 0 };
    {
        let puller: &mut dyn PullBack<std::ops::Range<u32>> = &mut tally;
        let mut range = 0..4;
        println!("{:?} {range:?}", puller.pull_ends(&mut range));
        println!("{:?}", drained(puller, 0..5));
    }
    let mut boxed: Box<dyn PullBack<std::vec::IntoIter<String>>> = Box::new(Tally { pulled: 10 });
    let words = vec!["x".to_owned(), "y".to_owned(), "z".to_owned()];
    println!("{:?}", drained(boxed.as_mut(), words.into_iter()));
    println!("{}", tally.pulled);

    let list: Box<dyn Listed<&'static str>> = Box::new(Numbers(vec![1, 2]));
    println!(
        "{} {}",
        list.labelled("own"),
        labelled(list.as_ref(), "lent")
    );

    println!("{:?}", first_of(&mut tally));
    println!(
        "{} {}",
        summed(&Joined(""), 1.5, 2.0),
        summed_words(&Joined(""))
    );
    println!("{:?}", Joined("ab").taken(&mut tally));
    println!("{:?}", restocked(&Joined("cd"), &mut tally));
    println!("{:?}", Held("efg".chars()).pulled(&mut tally));
}
