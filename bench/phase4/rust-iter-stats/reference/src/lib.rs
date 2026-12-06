use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::hash::Hash;

pub trait Stats: Iterator + Sized {
    fn mean(self) -> Option<f64>
    where
        Self::Item: Into<f64>,
    {
        let (n, s) = self.fold((0usize, 0.0), |(n, s), x| (n + 1, s + x.into()));
        if n == 0 { None } else { Some(s / n as f64) }
    }

    fn variance(self) -> Option<f64>
    where
        Self::Item: Into<f64>,
    {
        let xs: Vec<f64> = self.map(Into::into).collect();
        let m = xs.iter().copied().mean()?;
        xs.iter().map(|x| (x - m) * (x - m)).mean()
    }

    fn min_max(mut self) -> Option<(Self::Item, Self::Item)>
    where
        Self::Item: PartialOrd + Clone,
    {
        let first = self.next()?;
        Some(self.fold((first.clone(), first), |(lo, hi), x| {
            let lo = if x < lo { x.clone() } else { lo };
            let hi = if x > hi { x } else { hi };
            (lo, hi)
        }))
    }

    fn mode(self) -> Option<Self::Item>
    where
        Self::Item: Eq + Hash + Clone,
    {
        let mut counts = HashMap::new();
        let mut best: Option<(Self::Item, usize)> = None;
        for x in self {
            let c = counts.entry(x.clone()).or_insert(0usize);
            *c += 1;
            if best.as_ref().is_none_or(|b| *c > b.1) {
                best = Some((x, *c));
            }
        }
        best.map(|b| b.0)
    }

    fn runs(self) -> Runs<Self>
    where
        Self::Item: PartialEq,
    {
        Runs { iter: self, pending: None }
    }

    fn top_k(self, k: usize) -> Vec<Self::Item>
    where
        Self::Item: Ord,
    {
        let mut heap = BinaryHeap::with_capacity(k + 1);
        for x in self {
            heap.push(Reverse(x));
            if heap.len() > k {
                heap.pop();
            }
        }
        let mut v: Vec<Self::Item> = heap.into_iter().map(|r| r.0).collect();
        v.sort_by(|a, b| b.cmp(a));
        v
    }

    fn histogram(self, width: f64) -> Vec<(f64, usize)>
    where
        Self::Item: Into<f64>,
    {
        assert!(width > 0.0, "width must be positive");
        let mut b: HashMap<i64, usize> = HashMap::new();
        for x in self {
            *b.entry((x.into() / width).floor() as i64).or_default() += 1;
        }
        let mut v: Vec<(f64, usize)> = b.into_iter().map(|(k, c)| (k as f64 * width, c)).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v
    }
}

impl<I: Iterator> Stats for I {}

pub struct Runs<I: Iterator> {
    iter: I,
    pending: Option<I::Item>,
}

impl<I: Iterator> Iterator for Runs<I>
where
    I::Item: PartialEq,
{
    type Item = (I::Item, usize);
    fn next(&mut self) -> Option<Self::Item> {
        let first = self.pending.take().or_else(|| self.iter.next())?;
        let mut n = 1;
        for x in self.iter.by_ref() {
            if x == first {
                n += 1;
            } else {
                self.pending = Some(x);
                break;
            }
        }
        Some((first, n))
    }
}
