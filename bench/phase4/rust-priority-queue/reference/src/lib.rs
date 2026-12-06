use std::cmp::Ordering;
use std::ops::{Deref, DerefMut};

/// Each item carries its push number, so equal items leave in push order.
pub struct Heap<T, F> {
    items: Vec<(T, u64)>,
    cmp: F,
    next: u64,
}

pub struct PeekMut<'a, T, F: Fn(&T, &T) -> Ordering> {
    heap: &'a mut Heap<T, F>,
}

impl<T, F: Fn(&T, &T) -> Ordering> Heap<T, F> {
    pub fn with_cmp(cmp: F) -> Self {
        Heap { items: Vec::new(), cmp, next: 0 }
    }

    fn above(&self, a: usize, b: usize) -> bool {
        let (x, y) = (&self.items[a], &self.items[b]);
        match (self.cmp)(&x.0, &y.0) {
            Ordering::Equal => x.1 < y.1,
            o => o == Ordering::Greater,
        }
    }

    fn up(&mut self, mut i: usize) {
        while i > 0 && self.above(i, (i - 1) / 2) {
            self.items.swap(i, (i - 1) / 2);
            i = (i - 1) / 2;
        }
    }

    fn down(&mut self, mut i: usize) {
        loop {
            let mut top = i;
            for c in [2 * i + 1, 2 * i + 2] {
                if c < self.items.len() && self.above(c, top) {
                    top = c;
                }
            }
            if top == i {
                return;
            }
            self.items.swap(i, top);
            i = top;
        }
    }

    pub fn push(&mut self, item: T) {
        self.items.push((item, self.next));
        self.next += 1;
        self.up(self.items.len() - 1);
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.items.is_empty() {
            return None;
        }
        let last = self.items.len() - 1;
        self.items.swap(0, last);
        let top = self.items.pop().map(|p| p.0);
        self.down(0);
        top
    }

    pub fn peek(&self) -> Option<&T> {
        self.items.first().map(|p| &p.0)
    }

    pub fn peek_mut(&mut self) -> Option<PeekMut<'_, T, F>> {
        if self.items.is_empty() { None } else { Some(PeekMut { heap: self }) }
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn into_sorted_vec(mut self) -> Vec<T> {
        let mut out = Vec::with_capacity(self.len());
        while let Some(x) = self.pop() {
            out.push(x);
        }
        out
    }
}

impl<T: Ord> Heap<T, fn(&T, &T) -> Ordering> {
    pub fn max() -> Self {
        Heap::with_cmp(T::cmp as fn(&T, &T) -> Ordering)
    }

    pub fn min() -> Self {
        fn rev<T: Ord>(a: &T, b: &T) -> Ordering {
            b.cmp(a)
        }
        Heap::with_cmp(rev::<T> as fn(&T, &T) -> Ordering)
    }
}

impl<T, F: Fn(&T, &T) -> Ordering> Extend<T> for Heap<T, F> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, it: I) {
        for x in it {
            self.push(x);
        }
    }
}

impl<T: Ord> FromIterator<T> for Heap<T, fn(&T, &T) -> Ordering> {
    fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self {
        let mut h = Heap::max();
        h.extend(it);
        h
    }
}

impl<T, F: Fn(&T, &T) -> Ordering> Deref for PeekMut<'_, T, F> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.heap.items[0].0
    }
}

impl<T, F: Fn(&T, &T) -> Ordering> DerefMut for PeekMut<'_, T, F> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.heap.items[0].0
    }
}

impl<T, F: Fn(&T, &T) -> Ordering> Drop for PeekMut<'_, T, F> {
    fn drop(&mut self) {
        self.heap.down(0);
    }
}
