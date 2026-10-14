//! Leaving a labelled block or a loop early drops what it held, as leaving it at its end does.

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

pub fn main() {
    let result = 'outer: {
        let _a = Noisy(1);
        for index in 0..3 {
            let _b = Noisy(10 + index);
            if index == 1 {
                break 'outer index * 100;
            }
        }
        let _c = Noisy(99);
        0
    };
    println!("result {result}");
    let mut count = 0;
    'search: loop {
        let _d = Noisy(20 + count);
        count += 1;
        while count < 5 {
            let _e = Noisy(30 + count);
            count += 1;
            if count == 3 {
                continue 'search;
            }
            if count == 5 {
                break 'search;
            }
        }
    }
    println!("count {count}");
}
