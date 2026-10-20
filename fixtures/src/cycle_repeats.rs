//! `cycle` of iterators that borrow what they give, own what they give, or give values of the
//! program's: each round is a clone of the iterator as it was made.

#[derive(Debug)]
struct Player {
    name: String,
}

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
}

pub fn main() {
    let players = [
        Player {
            name: String::from("ann"),
        },
        Player {
            name: String::from("bo"),
        },
    ];
    let turns: Vec<&str> = players
        .iter()
        .cycle()
        .take(5)
        .map(|player| player.name.as_str())
        .collect();
    println!("{turns:?}");
    let words = vec![String::from("x"), String::from("y")];
    let repeated: Vec<String> = words.into_iter().cycle().take(5).collect();
    println!("{repeated:?}");
    let points = vec![Point { x: 1 }, Point { x: 2 }];
    let mut moved: Vec<Point> = points.into_iter().cycle().take(3).collect();
    moved[0].x = 9;
    println!("{moved:?}");
    let letters: String = "ab".chars().cycle().take(5).collect();
    println!("{letters}");
    let paired: Vec<(i32, char)> = (1..3).zip("xyz".chars()).cycle().take(5).collect();
    println!("{paired:?}");
    let chained: Vec<i32> = (0..2)
        .chain(5..6)
        .cycle()
        .skip(1)
        .step_by(2)
        .take(4)
        .collect();
    println!("{chained:?}");
    let mut empty = Vec::<i32>::new().into_iter().cycle();
    println!("{:?} {:?}", empty.next(), empty.size_hint());
    println!("{:?}", (0..3).cycle().size_hint());
}
