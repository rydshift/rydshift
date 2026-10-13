use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub fn main() {
    println!(
        "{:?} {:?} {:?}",
        Duration::ZERO,
        Duration::MAX,
        Duration::ZERO.is_zero()
    );
    let parts = [
        Duration::from_millis(1500),
        Duration::from_secs(2),
        Duration::from_micros(250),
    ];
    let total: Duration = parts.iter().sum();
    let owned: Duration = parts.into_iter().sum();
    println!("{total:?} {owned:?}");
    println!(
        "{:?}",
        UNIX_EPOCH
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs())
            .ok()
    );
    println!("{}", SystemTime::now().duration_since(UNIX_EPOCH).is_ok());
    println!("{:?} {:?}", total + Duration::from_secs(1), total * 2);
    println!("{:?} {:?}", total - Duration::from_millis(500), total / 4);
    let mut running = Duration::from_secs(1);
    running += Duration::from_millis(250);
    running -= Duration::from_millis(50);
    running *= 3;
    running /= 2;
    println!("{running:?} {}", running > total);
}
