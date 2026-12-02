use std::{collections::HashMap, hash::Hash};

#[derive(Debug)]
pub struct CountingSet<T>(HashMap<T, usize>);

impl<T> CountingSet<T>
where
    T: Hash + Eq,
{
    pub fn new() -> Self {
        CountingSet(HashMap::new())
    }

    pub fn insert(&mut self, t: T) {
        self.insert_count(t, 1);
    }

    pub fn insert_count(&mut self, t: T, count: usize) {
        if let Some(c) = self.0.get_mut(&t) {
            *c += count;
        } else {
            self.0.insert(t, count);
        }
    }

    pub fn remove_count(&mut self, t: T, count: usize) {
        if let Some(c) = self.0.get_mut(&t) {
            *c -= count.min(*c);

            if *c == 0 {
                self.0.remove(&t);
            }
        }
    }

    pub fn contains(&self, t: &T) -> bool {
        self.0.contains_key(t)
    }

    pub fn get_count(&self, t: &T) -> usize {
        self.0.get(t).copied().unwrap_or_default()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> <&Self as IntoIterator>::IntoIter {
        self.into_iter()
    }
}

impl<T> IntoIterator for CountingSet<T> {
    type Item = (T, usize);
    type IntoIter = <HashMap<T, usize> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a, T> IntoIterator for &'a CountingSet<T> {
    type Item = (&'a T, &'a usize);
    type IntoIter = <&'a HashMap<T, usize> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<T> FromIterator<T> for CountingSet<T>
where
    T: Hash + Eq,
{
    fn from_iter<U: IntoIterator<Item = T>>(iter: U) -> Self {
        let mut set = Self::new();

        for i in iter {
            set.insert(i);
        }

        set
    }
}

impl<T> FromIterator<(T, usize)> for CountingSet<T>
where
    T: Hash + Eq,
{
    fn from_iter<U: IntoIterator<Item = (T, usize)>>(iter: U) -> Self {
        let mut set = Self::new();

        for (i, c) in iter {
            set.insert_count(i, c);
        }

        set
    }
}

pub trait Countable<T> {
    fn counts(self) -> CountingSet<T>;
}

impl<T, U: IntoIterator<Item = T>> Countable<T> for U
where
    T: Hash + Eq,
{
    fn counts(self) -> CountingSet<T> {
        self.into_iter().collect()
    }
}
