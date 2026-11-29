#[derive(PartialEq, PartialOrd, Eq, Ord)]
struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn items(base: u32, count: u32) -> Vec<Noisy> {
    (0..count).map(|offset| Noisy(base + offset)).collect()
}

pub fn main() {
    println!("eq same {}", items(10, 2).into_iter().eq(items(10, 2)));
    println!("eq differ {}", items(20, 3).into_iter().eq(items(20, 1)));
    println!("ne {}", items(30, 2).into_iter().ne(items(31, 2)));
    println!("cmp {:?}", items(40, 2).into_iter().cmp(items(40, 3)));
    println!(
        "partial {:?}",
        items(50, 2).into_iter().partial_cmp(items(49, 2))
    );
    println!("lt {}", items(60, 1).into_iter().lt(items(61, 1)));
    println!("ge {}", items(70, 2).into_iter().ge(items(70, 2)));
    println!("sorted {}", items(80, 3).into_iter().is_sorted());
    let unsorted = vec![Noisy(92), Noisy(91), Noisy(93)];
    println!("unsorted {}", unsorted.into_iter().is_sorted());
    let total: u32 = items(100, 3).into_iter().map(|item| item.0).sum();
    println!("sum {total}");
    let product: u32 = items(2, 2).into_iter().map(|item| item.0).product();
    println!("product {product}");
    let all: Option<Vec<Noisy>> = items(110, 3).into_iter().map(Some).collect();
    println!("all {}", all.map_or(0, |gathered| gathered.len()));
    let stopped: Option<Vec<Noisy>> = items(120, 4)
        .into_iter()
        .map(|item| if item.0 == 122 { None } else { Some(item) })
        .collect();
    println!("stopped {}", stopped.is_none());
    let failed: Result<Vec<Noisy>, String> = items(130, 4)
        .into_iter()
        .map(|item| {
            if item.0 == 131 {
                Err(format!("bad {}", item.0))
            } else {
                Ok(item)
            }
        })
        .collect();
    match failed {
        Ok(gathered) => println!("gathered {}", gathered.len()),
        Err(message) => println!("failed {message}"),
    }
    let wrapped: Vec<Result<u32, String>> = [1u32, 2].into_iter().map(Ok).collect();
    let errors: Vec<Result<u32, u32>> = [3u32].into_iter().map(Err).collect();
    println!("{wrapped:?} {errors:?}");
    println!("end");
}
