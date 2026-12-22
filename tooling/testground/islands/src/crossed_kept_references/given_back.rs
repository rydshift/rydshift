//! What the island gives back: errors with payloads of its own, and references into what it keeps.

use std::sync::Arc;

use super::{
    Dial, Engine, Garage, Numbered, engine_of, faster, further, is_stalled, stalled, was_stalled,
};

pub(super) fn errors() {
    for code in [0, 1] {
        let error = stalled(code);
        println!("{error} {:?} {:?}", error.kind(), is_stalled(&error));
        let other = Arc::clone(&error);
        println!("{:?} {}", is_stalled(&other), was_stalled(&error));
        drop(error);
        println!(
            "{}",
            Arc::try_unwrap(other).is_ok_and(|error| was_stalled(&error))
        );
    }
}

pub(super) fn shown() {
    let garage = Garage::new(3);
    let all = garage.all();
    println!(
        "{} {}",
        all.len(),
        all.iter().map(|one| one.value.speed()).sum::<u32>()
    );
    if let Some(one) = garage.at(2) {
        println!("{one:?} {}", one.number);
    }
    println!("{}", garage.at(3).is_none());
    let copied: Vec<Engine> = all.iter().map(|one| one.value.clone()).collect();
    println!("{copied:?}");
}

pub(super) fn answers() {
    let (slow, quick) = (
        Numbered {
            number: 1,
            value: Engine::new("slow", 5),
        },
        Numbered {
            number: 2,
            value: Engine::new("quick", 50),
        },
    );
    let best = faster(&slow, &quick);
    println!("{best:?} {}", best.value.speed());
    println!("{:?}", engine_of(best));
    let mut quick = quick;
    quick.value.tune(1);
    println!("{:?} {:?}", engine_of(&quick), engine_of(&slow));
    let dials = (Dial::new(5), Dial::new(3));
    let turned = further(&dials);
    println!("{} {}", turned.turn(), dials.0.turn());
}
