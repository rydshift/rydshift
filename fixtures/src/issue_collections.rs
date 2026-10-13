use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

#[derive(Debug)]
struct Greeter {
    prefix: String,
}

impl Greeter {
    fn greet_person(&self, name: &str) -> String {
        format!("{} {name}", self.prefix)
    }
}

fn double_slice(values: &[i32]) -> Vec<i32> {
    values.iter().map(|value| value * 2).collect()
}

pub fn main() {
    let values = vec![1, 2, 3, 4, 5];
    println!(
        "iter map collect len = {:?} {:?}",
        values.iter().map(|value| value * 2).collect::<Vec<_>>(),
        values
            .iter()
            .map(|value| value * 2)
            .collect::<Vec<_>>()
            .len()
    );
    println!("slice map = {:?}", double_slice(&values));
    println!("slice index = {:?}", values.as_slice()[0]);
    println!("vec len = {:?}", values.len());

    let source = "a🦀é";
    println!("chars count = {:?}", source.chars().count());
    println!(
        "chars reverse = {:?}",
        source.chars().rev().collect::<String>()
    );
    println!(
        "char indices = {:?}",
        source.char_indices().collect::<Vec<_>>()
    );
    println!("bytes = {:?}", source.bytes().collect::<Vec<_>>());
    println!("non ascii len = {:?}", source.len());
    println!("string byte slice = {:?}", &source[1..5]);

    let text = "  red  blue\nred ".to_string();
    println!("string trim = {:?}", text.trim());
    println!(
        "string whitespace = {:?}",
        text.split_whitespace().collect::<Vec<_>>()
    );
    println!("string starts_with = {:?}", text.starts_with("  red"));
    println!("string find = {:?}", text.find("blue"));
    println!("string replace = {:?}", text.replace("red", "green"));
    println!("string cmp = {:?}", "é".cmp("z"));

    println!("windows = {:?}", values.windows(3).collect::<Vec<_>>());
    println!("chunks = {:?}", values.chunks(2).collect::<Vec<_>>());
    println!("binary search = {:?}", values.binary_search(&3));
    println!("contains = {:?}", values.contains(&4));
    println!(
        "iter reverse = {:?}",
        values.iter().rev().copied().collect::<Vec<_>>()
    );
    println!("first last = {:?} {:?}", values.first(), values.last());
    println!("split at = {:?}", values.split_at(2));

    let from_map = HashMap::from([("b", 2), ("a", 1), ("c", 3)]);
    let sorted_map: BTreeMap<_, _> = from_map.into_iter().collect();
    println!("hash map from sorted = {:?}", sorted_map);

    let mut vector_map: HashMap<&str, Vec<i32>> = HashMap::new();
    vector_map.entry("items").or_default().push(3);
    println!("entry vec = {:?}", vector_map.get("items"));
    let mut string_map: HashMap<&str, String> = HashMap::new();
    string_map.entry("text").or_default().push_str("hello");
    println!("entry string = {:?}", string_map.get("text"));
    let mut number_map: HashMap<&str, i32> = HashMap::new();
    *number_map.entry("count").or_default() += 2;
    println!("entry number = {:?}", number_map.get("count"));
    let consumed = HashMap::from([("b", 2), ("a", 1)]);
    let mut consumed_pairs: Vec<_> = consumed.into_iter().collect();
    consumed_pairs.sort();
    println!("map into iter = {:?}", consumed_pairs);

    println!("range from take = {:?}", (0..).take(5).collect::<Vec<_>>());
    println!(
        "range from skip = {:?}",
        (10..).skip(3).take(4).collect::<Vec<_>>()
    );

    let boxed = Box::new(Greeter {
        prefix: "boxed".to_string(),
    });
    println!("box autoderef = {:?}", boxed.greet_person("Ada"));
    let shared = Rc::new(Greeter {
        prefix: "shared".to_string(),
    });
    println!("rc autoderef = {:?}", shared.greet_person("Lin"));
    let cloned_values = values.clone();
    println!("vec clone = {:?}", cloned_values);
}
