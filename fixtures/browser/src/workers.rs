//! A worker running a function of the crate, with typed messages both ways.

use std::collections::HashMap;

use rydshift::web::Error;
use rydshift::web::events::EventListener;
use rydshift::web::sys::Global;
use rydshift::web::worker::{Worker, WorkerScope};

/// What the page asks the worker.
pub enum Job {
    Sum(Vec<u32>),
    SumMap(HashMap<String, u8>),
    Echo(String),
    /// A function of the crate's, applied to the value in the worker.
    Apply(fn(u32) -> u32, u32),
}

/// What the worker answers.
pub struct Answer {
    pub asked: u32,
    pub text: String,
}

pub struct Envelope<Value> {
    pub value: Value,
}

impl<Value> Drop for Envelope<Value> {
    fn drop(&mut self) {}
}

/// Runs in the worker: answers each job, until the page stops it.
fn answer(scope: WorkerScope<Job, Answer>) {
    let replying = scope.clone();
    let mut asked = 0_u32;
    scope
        .on_message(move |job| {
            asked = asked.saturating_add(1);
            let text = match job {
                Job::Sum(values) => values
                    .iter()
                    .copied()
                    .fold(0_u32, u32::saturating_add)
                    .to_string(),
                Job::SumMap(values) => values
                    .values()
                    .copied()
                    .fold(0_u8, u8::saturating_add)
                    .to_string(),
                Job::Echo(text) => text,
                Job::Apply(function, value) => function(value).to_string(),
            };
            replying.post(&Answer { asked, text });
        })
        .forget();
}

/// What a job hands the worker to apply.
fn doubled(value: u32) -> u32 {
    value.saturating_mul(2)
}

fn answer_also(scope: WorkerScope<Job, Answer>) {
    answer(scope);
}

fn echo_envelope(scope: WorkerScope<Envelope<String>, Envelope<String>>) {
    let replying = scope.clone();
    scope
        .on_message(move |message| replying.post(&message))
        .forget();
}

/// Spawns the worker, asks it to sum, and keeps the last answer's text in `last`.
pub fn ask(
    scope: &Global,
    last: std::rc::Rc<std::cell::RefCell<String>>,
) -> Result<(Worker<Job, Answer>, EventListener), Error> {
    let entry: fn(WorkerScope<Job, Answer>) = answer;
    let worker = Worker::spawn(scope, entry)?;
    let listener = worker.on_message(move |answer: Answer| *last.borrow_mut() = answer.text);
    worker.post(&Job::Sum(vec![1, 2, 3]));
    worker.post(&Job::SumMap(HashMap::from([
        ("left".to_string(), 4),
        ("right".to_string(), 5),
    ])));
    worker.post(&Job::Echo("hello".to_string()));
    worker.post(&Job::Apply(doubled, 21));
    worker.post(&Job::Apply(|value| value.saturating_add(1), 41));
    Ok((worker, listener))
}

/// Spawns either of two statically known worker modules from a runtime choice.
pub fn ask_chosen(scope: &Global, first: bool) -> Result<Worker<Job, Answer>, Error> {
    let entry: fn(WorkerScope<Job, Answer>) = if first { answer } else { answer_also };
    Ok(Worker::spawn(scope, entry)?)
}

/// Spawns either a named worker entry or the standard drop entry.
pub fn ask_chosen_drop(scope: &Global, discard: bool) -> Result<Worker<Job, Answer>, Error> {
    let entry: fn(WorkerScope<Job, Answer>) = if discard { std::mem::drop } else { answer };
    Ok(Worker::spawn(scope, entry)?)
}

pub fn ask_generic(scope: &Global) -> Result<Worker<Envelope<String>, Envelope<String>>, Error> {
    Ok(Worker::spawn(scope, echo_envelope)?)
}

/// A standard type with a byte codec can be a worker message in either direction.
pub fn discard_fmt_error(
    scope: &Global,
) -> Result<Worker<std::fmt::Error, std::fmt::Error>, Error> {
    Ok(Worker::spawn(scope, std::mem::drop)?)
}

/// A dependency function is imported by the worker module beside this module.
pub fn discard(scope: &Global) -> Result<Worker<Job, Answer>, Error> {
    Ok(Worker::spawn(scope, std::mem::drop)?)
}

/// A worker's function handed in, which nothing where the worker is spawned names.
pub fn ask_handed(
    scope: &Global,
    entry: fn(WorkerScope<Job, Answer>),
) -> Result<Worker<Job, Answer>, Error> {
    Ok(Worker::spawn(scope, entry)?)
}

/// Worker functions kept in a struct, one chosen by an index known only when it runs.
pub struct Entries {
    pub all: [fn(WorkerScope<Job, Answer>); 2],
}

pub fn ask_indexed(scope: &Global, index: usize) -> Result<Worker<Job, Answer>, Error> {
    let entries = Entries {
        all: [answer, answer_also],
    };
    let entry = entries.all.get(index).copied().unwrap_or(answer);
    ask_handed(scope, entry)
}

/// A closure a worker runs, which its module is written of.
pub fn ask_closure(scope: &Global) -> Result<Worker<u32, u32>, Error> {
    Ok(Worker::spawn(scope, |worker: WorkerScope<u32, u32>| {
        let replying = worker.clone();
        worker
            .on_message(move |value: u32| replying.post(&value.saturating_mul(2)))
            .forget();
    })?)
}

/// A closure a binding holds, which a worker runs.
pub fn ask_bound_closure(scope: &Global) -> Result<Worker<u32, u32>, Error> {
    let doubling = |worker: WorkerScope<u32, u32>| {
        let replying = worker.clone();
        worker
            .on_message(move |value: u32| replying.post(&value.saturating_mul(2)))
            .forget();
    };
    Ok(Worker::spawn(scope, doubling)?)
}

/// A discriminant crosses as the integer it holds, read back with that integer's records.
pub fn discard_discriminant(
    scope: &Global,
) -> Result<Worker<std::mem::Discriminant<Job>, std::mem::Discriminant<Job>>, Error> {
    Ok(Worker::spawn(scope, std::mem::drop)?)
}

/// An array of the length generic code is handed crosses at that length.
pub fn discard_array<const LENGTH: usize>(
    scope: &Global,
) -> Result<Worker<[u8; LENGTH], [u8; LENGTH]>, Error> {
    Ok(Worker::spawn(scope, std::mem::drop)?)
}

pub fn discard_pair(scope: &Global) -> Result<Worker<[u8; 2], [u8; 2]>, Error> {
    discard_array::<2>(scope)
}

thread_local! {
    /// What each side of a worker counts of its own.
    static COUNTED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Runs in the worker: counts on its own copy of the thread-local each key it is sent names.
fn count_with(scope: WorkerScope<&'static std::thread::LocalKey<std::cell::Cell<u32>>, u32>) {
    let replying = scope.clone();
    scope
        .on_message(move |key| {
            key.with(|count| count.set(count.get().saturating_add(1)));
            replying.post(&key.with(std::cell::Cell::get));
        })
        .forget();
}

/// Sends a worker the key of a thread-local, which names the worker's own copy of it.
pub fn count_through(
    scope: &Global,
) -> Result<Worker<&'static std::thread::LocalKey<std::cell::Cell<u32>>, u32>, Error> {
    let worker = Worker::spawn(scope, count_with)?;
    worker.post(&&COUNTED);
    Ok(worker)
}

/// What a worker is sent to measure, of whichever shape.
pub trait Shape {
    fn area(&self) -> u32;
}

pub struct Square {
    pub side: u32,
}

impl Shape for Square {
    fn area(&self) -> u32 {
        self.side.saturating_mul(self.side)
    }
}

/// Runs in the worker: answers each shape it is sent with its area.
fn measure(scope: WorkerScope<Box<dyn Shape + Send>, u32>) {
    let replying = scope.clone();
    scope
        .on_message(move |shape| replying.post(&shape.area()))
        .forget();
}

/// Sends a worker a trait object, which crosses as the value it was made of.
pub fn measure_through(scope: &Global) -> Result<Worker<Box<dyn Shape + Send>, u32>, Error> {
    let worker = Worker::spawn(scope, measure)?;
    let shape: Box<dyn Shape + Send> = Box::new(Square { side: 4 });
    worker.post(&shape);
    Ok(worker)
}

/// An error of the crate's, which an `io::Error` holds.
#[derive(Debug)]
pub struct Failure {
    pub code: u32,
}

impl std::fmt::Display for Failure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "failed with {}", self.code)
    }
}

impl std::error::Error for Failure {}

/// Runs in the worker: answers each error it is sent with what it writes.
fn describe(scope: WorkerScope<std::io::Error, String>) {
    let replying = scope.clone();
    scope
        .on_message(move |error| replying.post(&error.to_string()))
        .forget();
}

/// Sends a worker errors of io, one of them holding an error of the crate's.
pub fn describe_through(scope: &Global) -> Result<Worker<std::io::Error, String>, Error> {
    let worker = Worker::spawn(scope, describe)?;
    let failure: Box<dyn std::error::Error + Send + Sync> = Box::new(Failure { code: 7 });
    worker.post(&std::io::Error::other(failure));
    worker.post(&std::io::Error::from(std::io::ErrorKind::NotFound));
    // An object the standard library's `From` makes, of an error of the crate's and of text.
    let converted: Box<dyn std::error::Error + Send + Sync> = Failure { code: 8 }.into();
    worker.post(&std::io::Error::other(converted));
    worker.post(&std::io::Error::other("out of room"));
    Ok(worker)
}

/// Runs in the worker: answers each reader it is sent with the line it reads, from the buffer it
/// was sent with.
fn read_line(scope: WorkerScope<std::io::BufReader<std::io::Cursor<Vec<u8>>>, String>) {
    let replying = scope.clone();
    scope
        .on_message(move |mut reader| {
            let mut line = String::new();
            let answer = match std::io::BufRead::read_line(&mut reader, &mut line) {
                Ok(_) => line,
                Err(error) => error.to_string(),
            };
            replying.post(&answer);
        })
        .forget();
}

/// Sends a worker a buffered reader that has read ahead, whose buffer crosses with it.
#[expect(
    clippy::type_complexity,
    reason = "the fixture spawns a worker for a reader of a cursor of bytes, the type a message names"
)]
pub fn read_through(
    scope: &Global,
) -> Result<Worker<std::io::BufReader<std::io::Cursor<Vec<u8>>>, String>, Error> {
    let worker = Worker::spawn(scope, read_line)?;
    let mut reader = std::io::BufReader::new(std::io::Cursor::new(b"first\nsecond\n".to_vec()));
    let mut first = String::new();
    let _ = std::io::BufRead::read_line(&mut reader, &mut first);
    worker.post(&reader);
    Ok(worker)
}

/// What spawns a worker of its own kind of message, from a default every impl shares: each call
/// hands the codec of the message the impl's trait argument names.
pub trait Sending<Message: 'static> {
    fn sent(&self, scope: &Global) -> Result<Worker<Message, u8>, Error> {
        Ok(Worker::spawn(scope, run_sending::<Message>)?)
    }
}

fn run_sending<Message: 'static>(scope: WorkerScope<Message, u8>) {
    let replying = scope.clone();
    scope.on_message(move |_| replying.post(&1)).forget();
}

pub struct TextSender;

impl Sending<String> for TextSender {}

/// Spawns a worker through a trait's default, whose message the impl chooses.
pub fn send_through(scope: &Global) -> Result<Worker<String, u8>, Error> {
    let worker = TextSender.sent(scope)?;
    worker.post(&"hello".to_string());
    Ok(worker)
}

/// Runs in the worker: answers each iterator it is sent with the sum of what it has left.
fn sum_left(scope: WorkerScope<std::vec::IntoIter<u32>, u32>) {
    let replying = scope.clone();
    scope
        .on_message(move |left| replying.post(&left.fold(0_u32, u32::saturating_add)))
        .forget();
}

/// Sends a worker a vector's iterator that has given up its first element.
pub fn sum_through(scope: &Global) -> Result<Worker<std::vec::IntoIter<u32>, u32>, Error> {
    let worker = Worker::spawn(scope, sum_left)?;
    let mut left = vec![1_u32, 2, 3].into_iter();
    let _ = left.next();
    worker.post(&left);
    Ok(worker)
}

/// Runs in the worker: answers each counted iterator with the sum of each count and item.
fn sum_counted(
    scope: WorkerScope<std::iter::Enumerate<std::iter::Skip<std::vec::IntoIter<u32>>>, u32>,
) {
    let replying = scope.clone();
    scope
        .on_message(move |counted| {
            let sum = counted.fold(0_u32, |sum, (count, item)| {
                sum.saturating_add(u32::try_from(count).unwrap_or(u32::MAX))
                    .saturating_add(item)
            });
            replying.post(&sum);
        })
        .forget();
}

/// Sends a worker an adapter of an adapter, whose state crosses with its source's.
#[expect(
    clippy::type_complexity,
    reason = "the fixture spawns a worker for an adapter of an adapter, the type a message names"
)]
pub fn count_left_through(
    scope: &Global,
) -> Result<Worker<std::iter::Enumerate<std::iter::Skip<std::vec::IntoIter<u32>>>, u32>, Error> {
    let worker = Worker::spawn(scope, sum_counted)?;
    let mut counted = vec![10_u32, 20, 30, 40].into_iter().skip(1).enumerate();
    let _ = counted.next();
    worker.post(&counted);
    Ok(worker)
}

static NUMBERS: [u32; 3] = [7, 8, 9];

/// What `mix_through` sends: a cycle of a list beside a fused copy of borrowed numbers and then
/// a repetition, taken a few at a time.
type Mixed = std::iter::Take<
    std::iter::Zip<
        std::iter::Cycle<std::collections::linked_list::IntoIter<u32>>,
        std::iter::Chain<
            std::iter::Fuse<std::iter::Copied<std::vec::IntoIter<&'static u32>>>,
            std::iter::RepeatN<u32>,
        >,
    >,
>;

/// Runs in the worker: answers each mixed iterator with each pair folded into one number.
fn sum_mixed(scope: WorkerScope<Mixed, u32>) {
    let replying = scope.clone();
    scope
        .on_message(move |mixed| {
            let sum = mixed.fold(0_u32, |sum, (left, right)| {
                sum.wrapping_mul(31)
                    .wrapping_add(left.wrapping_mul(100))
                    .wrapping_add(right)
            });
            replying.post(&sum);
        })
        .forget();
}

/// Sends a worker a cycle that has started again, zipped with a chain whose first half ran out.
pub fn mix_through(scope: &Global) -> Result<Worker<Mixed, u32>, Error> {
    let worker = Worker::spawn(scope, sum_mixed)?;
    let list: std::collections::LinkedList<u32> = [1, 2].into_iter().collect();
    let borrowed: Vec<&'static u32> = NUMBERS.iter().collect();
    let mut mixed = list
        .into_iter()
        .cycle()
        .zip(
            borrowed
                .into_iter()
                .copied()
                .fuse()
                .chain(std::iter::repeat_n(5, 4)),
        )
        .take(6);
    let _ = mixed.next();
    let _ = mixed.next();
    let _ = mixed.next();
    worker.post(&mixed);
    Ok(worker)
}

static LABELS: [&str; 2] = ["one", "three"];

/// What `label_through` sends: borrowed labels cloned, then one repeated, each counted.
type Labelled = std::iter::Take<
    std::iter::Enumerate<
        std::iter::Chain<
            std::iter::Cloned<std::vec::IntoIter<&'static String>>,
            std::iter::Repeat<String>,
        >,
    >,
>;

/// Runs in the worker: answers each labelled iterator with each count times its label's length.
fn measure_labels(scope: WorkerScope<Labelled, u32>) {
    let replying = scope.clone();
    scope
        .on_message(move |labelled| {
            let sum = labelled.fold(0_u32, |sum, (count, label)| {
                let weight = u32::try_from(count.wrapping_add(1)).unwrap_or(u32::MAX);
                let length = u32::try_from(label.len()).unwrap_or(u32::MAX);
                sum.wrapping_add(weight.wrapping_mul(length))
            });
            replying.post(&sum);
        })
        .forget();
}

/// Sends a worker labels that clone as it steps them and a repetition that clones its value.
pub fn label_through(scope: &Global) -> Result<Worker<Labelled, u32>, Error> {
    let worker = Worker::spawn(scope, measure_labels)?;
    let owned: &'static [String] = LABELS.map(String::from).to_vec().leak();
    let borrowed: Vec<&'static String> = owned.iter().collect();
    let mut labelled = borrowed
        .into_iter()
        .cloned()
        .chain(std::iter::repeat("eleven".to_string()))
        .enumerate()
        .take(5);
    let _ = labelled.next();
    worker.post(&labelled);
    Ok(worker)
}

static WEIGHTS: [u32; 3] = [3, 4, 5];

static SPARE: Option<u32> = Some(6);

/// What `lend_through` sends: text's characters by where each starts, beside borrowed numbers
/// and then a borrowed option's.
type Lending = std::iter::Zip<
    std::iter::Skip<std::str::CharIndices<'static>>,
    std::iter::Chain<std::slice::Iter<'static, u32>, std::option::Iter<'static, u32>>,
>;

/// Runs in the worker: answers each lending iterator with each start, character and number
/// folded into one number.
fn weigh_lent(scope: WorkerScope<Lending, u32>) {
    let replying = scope.clone();
    scope
        .on_message(move |lending| {
            let sum = lending.fold(0_u32, |sum, ((start, character), weight)| {
                let start = u32::try_from(start).unwrap_or(u32::MAX);
                sum.wrapping_mul(7)
                    .wrapping_add(start.wrapping_mul(u32::from(character)))
                    .wrapping_add(*weight)
            });
            replying.post(&sum);
        })
        .forget();
}

/// Sends a worker iterators that borrow what they step through, each part way along.
pub fn lend_through(scope: &Global) -> Result<Worker<Lending, u32>, Error> {
    let worker = Worker::spawn(scope, weigh_lent)?;
    let mut lending = "añb€cd"
        .char_indices()
        .skip(1)
        .zip(WEIGHTS.iter().chain(SPARE.iter()));
    let _ = lending.next();
    worker.post(&lending);
    Ok(worker)
}

/// What `map_through` sends: a map's values by value, a map's range beside windows and then
/// chunks of a slice, and a set's elements by value and then copies of a deque's lent.
type Mapped = (
    std::collections::btree_map::IntoValues<u32, String>,
    std::iter::Zip<
        std::collections::btree_map::Range<'static, u32, u32>,
        std::iter::Chain<std::slice::Windows<'static, u32>, std::slice::Chunks<'static, u32>>,
    >,
    std::iter::Chain<
        std::collections::btree_set::IntoIter<u32>,
        std::iter::Copied<std::collections::vec_deque::Iter<'static, u32>>,
    >,
);

/// Runs in the worker: answers each with its parts folded into one number.
fn fold_mapped(scope: WorkerScope<Mapped, u32>) {
    let replying = scope.clone();
    scope
        .on_message(move |(values, ranged, elements)| {
            let lengths = values.fold(0_u32, |sum, value| {
                sum.wrapping_add(u32::try_from(value.len()).unwrap_or(u32::MAX))
            });
            let ranged = ranged.fold(0_u32, |sum, ((key, value), piece)| {
                let piece = piece
                    .iter()
                    .fold(0_u32, |total, part| total.wrapping_add(*part));
                sum.wrapping_mul(11)
                    .wrapping_add(key.wrapping_mul(*value))
                    .wrapping_add(piece)
            });
            let elements = elements.fold(0_u32, |sum, element| {
                sum.wrapping_mul(3).wrapping_add(element)
            });
            replying.post(&lengths.wrapping_add(ranged).wrapping_add(elements));
        })
        .forget();
}

/// Sends a worker a map's, a slice's, a set's and a deque's iterators, each part way along.
pub fn map_through(scope: &Global) -> Result<Worker<Mapped, u32>, Error> {
    let worker = Worker::spawn(scope, fold_mapped)?;
    let named: std::collections::BTreeMap<u32, String> = [
        (1, "a".to_string()),
        (2, "bb".to_string()),
        (3, "ccc".to_string()),
    ]
    .into_iter()
    .collect();
    let mut values = named.into_values();
    let _ = values.next();
    let pairs: &'static std::collections::BTreeMap<u32, u32> = Box::leak(Box::new(
        [(1, 10), (2, 20), (3, 30), (4, 40)].into_iter().collect(),
    ));
    let slice: &'static [u32] = Box::leak(Box::new([1_u32, 2, 3, 4, 5]));
    let mut ranged = pairs
        .range(2..)
        .zip(slice.windows(2).chain(slice.chunks(2)));
    let _ = ranged.next();
    let set: std::collections::BTreeSet<u32> = [9, 4, 6].into_iter().collect();
    let deque: &'static std::collections::VecDeque<u32> =
        Box::leak(Box::new([7_u32, 8].into_iter().collect()));
    let mut elements = set.into_iter().chain(deque.iter().copied());
    let _ = elements.next();
    worker.post(&(values, ranged, elements));
    Ok(worker)
}

/// Whether `character` ends a field, which a split of text calls as it searches.
fn ends_field(character: char) -> bool {
    character == ';' || character == '|'
}

/// What `split_through` sends: words, the lines after the first, a split by a needle of text,
/// and a split by a function of the crate's, each part way through.
type Splits = (
    std::str::SplitWhitespace<'static>,
    std::iter::Skip<std::str::Lines<'static>>,
    std::str::Split<'static, &'static str>,
    std::str::Split<'static, fn(char) -> bool>,
);

/// Runs in the worker: answers each with the lengths of the pieces it has left folded in order.
fn measure_splits(scope: WorkerScope<Splits, u32>) {
    let replying = scope.clone();
    scope
        .on_message(move |(words, lines, needled, fielded)| {
            let measured =
                words
                    .chain(lines)
                    .chain(needled)
                    .chain(fielded)
                    .fold(0_u32, |sum, piece| {
                        sum.wrapping_mul(13)
                            .wrapping_add(u32::try_from(piece.len()).unwrap_or(u32::MAX))
                    });
            replying.post(&measured);
        })
        .forget();
}

/// Sends a worker splits of text whose searchers have each stepped.
pub fn split_through(scope: &Global) -> Result<Worker<Splits, u32>, Error> {
    let worker = Worker::spawn(scope, measure_splits)?;
    let mut words = "  one two\tthree  four ".split_whitespace();
    let _ = words.next();
    let mut lines = "first\nsecond\r\nthird\n\nfifth".lines().skip(1);
    let _ = lines.next();
    let mut needled = "a--bb--ccc----d".split("--");
    let _ = needled.next();
    let field: fn(char) -> bool = ends_field;
    let mut fielded = "x;yy|zzz;;w".split(field);
    let _ = fielded.next();
    worker.post(&(words, lines, needled, fielded));
    Ok(worker)
}

/// What `search_through` sends: where a character matches beside a counted split, words at
/// ASCII whitespace, a split from the back by either of two characters, ending each piece, and a
/// counted split from the back by a function of the crate's.
type Searched = (
    std::iter::Zip<std::str::MatchIndices<'static, char>, std::str::SplitN<'static, &'static str>>,
    std::str::SplitAsciiWhitespace<'static>,
    std::str::RSplitTerminator<'static, [char; 2]>,
    std::str::RSplitN<'static, fn(char) -> bool>,
);

/// Runs in the worker: answers each with what it has left folded in order.
fn measure_searched(scope: WorkerScope<Searched, u32>) {
    let replying = scope.clone();
    scope
        .on_message(move |(matched, words, ended, counted)| {
            let length = |piece: &str| u32::try_from(piece.len()).unwrap_or(u32::MAX);
            let matched = matched.fold(0_u32, |sum, ((start, found), piece)| {
                let start = u32::try_from(start).unwrap_or(u32::MAX);
                sum.wrapping_mul(17)
                    .wrapping_add(start)
                    .wrapping_add(length(found))
                    .wrapping_add(length(piece))
            });
            let rest = words
                .chain(ended)
                .chain(counted)
                .fold(matched, |sum, piece| {
                    sum.wrapping_mul(5).wrapping_add(length(piece))
                });
            replying.post(&rest);
        })
        .forget();
}

/// Sends a worker searches of text whose searchers have each stepped.
pub fn search_through(scope: &Global) -> Result<Worker<Searched, u32>, Error> {
    let worker = Worker::spawn(scope, measure_searched)?;
    let mut matched = "abcabcab"
        .match_indices('b')
        .zip("one::two::three::four".splitn(3, "::"));
    let _ = matched.next();
    let mut words = " alpha  beta\tgamma ".split_ascii_whitespace();
    let _ = words.next();
    let mut ended = "a,b;c,d;".rsplit_terminator([',', ';']);
    let _ = ended.next();
    let field: fn(char) -> bool = ends_field;
    let mut counted = "p;qq|rrr;s".rsplitn(3, field);
    let _ = counted.next();
    worker.post(&(matched, words, ended, counted));
    Ok(worker)
}
