use std::cell::{Cell, RefCell, RefMut};
use std::rc::Rc;
use std::sync::{Arc, Mutex, RwLock};

#[derive(Clone, Debug, Default)]
struct Config {
    name: String,
    level: u32,
}

pub fn main() {
    borrowed_cells();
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
    let lesser_cell = Cell::new(2);
    let greater_cell = Cell::new(5);
    println!(
        "{:?} {:?}",
        lesser_cell.partial_cmp(&greater_cell),
        lesser_cell.cmp(&greater_cell)
    );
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
    let lesser_refcell = RefCell::new(3);
    let greater_refcell = RefCell::new(8);
    println!(
        "{:?} {:?}",
        lesser_refcell.partial_cmp(&greater_refcell),
        lesser_refcell.cmp(&greater_refcell)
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
    let mutex_slice: Box<Mutex<[i32]>> = Box::new(Mutex::new([1, 2, 3]));
    mutex_slice.lock().unwrap()[1] = 8;
    println!("mutex slice {:?}", &*mutex_slice.lock().unwrap());
    let rwlock_slice: Box<RwLock<[i32]>> = Box::new(RwLock::new([4, 5]));
    rwlock_slice.write().unwrap()[0] = 9;
    println!("rwlock slice {:?}", &*rwlock_slice.read().unwrap());

    let mut locks = [Mutex::new(1), Mutex::new(2)];
    *locks.first_mut().unwrap() = Mutex::new(3);
    *locks.get_mut(1).unwrap() = Mutex::new(4);
    locks[0] = Mutex::new(5);
    for lock in &mut locks {
        #[expect(
            clippy::mut_mutex_lock,
            reason = "the fixture exercises locking and then replacing a mutable lock place"
        )]
        let value = *lock.lock().unwrap();
        *lock = Mutex::new(value + 10);
    }
    println!(
        "locked places {} {}",
        *locks[0].lock().unwrap(),
        *locks[1].lock().unwrap()
    );

    let mut optional = Some(Mutex::new(6));
    *optional.as_mut().unwrap() = Mutex::new(7);
    let mut resulted: Result<Mutex<i32>, Mutex<i32>> = Err(Mutex::new(8));
    if let Err(lock) = resulted.as_mut() {
        *lock = Mutex::new(9);
    }
    println!(
        "locked variants {} {}",
        *optional.unwrap().lock().unwrap(),
        *resulted.unwrap_err().lock().unwrap()
    );
}

/// Cells over places a `&mut` reaches, which every write through the cell changes: a number, a
/// struct and the elements of a slice.
fn borrowed_cells() {
    let mut count = 3u32;
    let counter = Cell::from_mut(&mut count);
    counter.set(counter.get() * 7);
    let read = counter.get();
    println!("from_mut {read} {count}");
    let mut config = Config {
        name: "placed".to_owned(),
        level: 1,
    };
    let held = Cell::from_mut(&mut config);
    held.set(Config {
        name: "set".to_owned(),
        level: 2,
    });
    let taken = held.take();
    println!("{taken:?} {config:?}");
    let mut numbers = [1u16, 2, 3];
    let elements: &Cell<[u16]> = Cell::from_mut(&mut numbers[..]);
    println!("{}", std::mem::size_of_val(elements));
    numbers[0] = 4;
    println!("{numbers:?}");
}
