use std::cell::{Cell, RefCell, RefMut};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Config {
    name: String,
    level: u32,
}

pub fn main() {
    let boxed = Box::new(Config {
        name: "boxed".to_string(),
        level: 1,
    });
    let inner = *boxed;
    println!("{inner:?}");
    let mut shared = Rc::new(5);
    if let Some(value) = Rc::get_mut(&mut shared) {
        *value += 1;
    }
    let other = Rc::clone(&shared);
    let blocked = Rc::get_mut(&mut shared).is_none();
    println!("{shared} {blocked}");
    *Rc::make_mut(&mut shared) += 10;
    println!("{shared} {other}");
    drop(other);
    println!("{:?}", Rc::into_inner(shared));
    let mut config = Rc::new(Config {
        name: "rc".to_string(),
        level: 2,
    });
    let alias = Rc::clone(&config);
    Rc::make_mut(&mut config).level = 9;
    if let Some(unique) = Rc::get_mut(&mut config) {
        unique.name.push('!');
    }
    println!("{config:?} {alias:?}");
    println!("{:?}", Rc::into_inner(alias).map(|config| config.level));
    let mut atomic = Arc::new(String::from("arc"));
    Arc::make_mut(&mut atomic).push_str("-mut");
    println!(
        "{atomic} {:?}",
        Arc::get_mut(&mut atomic).map(|text| text.len())
    );
    println!("{:?}", Arc::into_inner(atomic));
    let cell = Cell::new(7);
    println!("{} {}", cell.take(), cell.get());
    let text_cell = Cell::new(String::from("taken"));
    println!("{:?} {:?}", text_cell.take(), text_cell.take());
    let refcell = RefCell::new(vec![1, 2, 3]);
    let previous = refcell.replace_with(|values| values.iter().map(|value| value * 2).collect());
    println!("{previous:?} {:?}", refcell.borrow());
    println!("{:?} {:?}", refcell.take(), refcell.borrow());
    let counter = RefCell::new(1);
    println!(
        "{} {}",
        counter.replace_with(|value| *value + 4),
        counter.borrow()
    );
    let config_cell = RefCell::new(Config {
        name: "cell".to_string(),
        level: 3,
    });
    {
        let mut level = RefMut::map(config_cell.borrow_mut(), |config| &mut config.level);
        *level += 1;
    }
    {
        let mut name = RefMut::map(config_cell.borrow_mut(), |config| &mut config.name);
        name.push_str("-mapped");
    }
    println!("{:?}", config_cell.borrow());
    let mut mutex = Mutex::new(3);
    *mutex.get_mut().unwrap() += 1;
    let mut guarded = Mutex::new(Config::default());
    guarded.get_mut().unwrap().name.push_str("locked");
    println!("{} {:?}", mutex.lock().unwrap(), guarded.lock().unwrap());
}
