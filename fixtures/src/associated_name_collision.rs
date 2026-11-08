//! A trait impl parameter named like an associated type of the trait, where the associated type
//! is another type. The witness keeps the associated type's protocol name and renames its generic.

trait HasItem {
    type Item;

    fn item(self) -> Self::Item;
}

struct Holder<Item>(Item);

impl<Item> HasItem for Holder<Item> {
    type Item = u8;

    fn item(self) -> u8 {
        7
    }
}

fn read<Value: HasItem>(value: Value) -> Value::Item {
    value.item()
}

pub fn main() {
    println!("{}", read(Holder(String::from("held"))));
}
