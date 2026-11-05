//@ backend: typescript

pub trait Ranking {
    fn ranked<K: Ord>(&self, keys: Vec<K>) -> Vec<K>;
}

pub struct Plain;

impl Ranking for Plain {
    //~^ ERROR rydshift: the TypeScript back end does not translate a trait's method that sorts what its own type parameters build
    fn ranked<K: Ord>(&self, mut keys: Vec<K>) -> Vec<K> {
        keys.sort();
        keys
    }
}

pub fn ranked<R: Ranking>(ranking: &R) -> Vec<u8> {
    ranking.ranked(vec![3, 1, 2])
}
