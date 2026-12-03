use std::collections::VecDeque;
use std::iter::Peekable;
use std::ops::{Add, Sub};

/// Extra methods for every iterator.
pub trait IterRuns: Iterator + Sized {
    fn runs(self) -> Runs<Self>
    where
        Self::Item: PartialEq,
    {
        Runs { iter: self.peekable() }
    }

    fn split_when<F>(self, split: F) -> SplitWhen<Self, F>
    where
        F: FnMut(&Self::Item, &Self::Item) -> bool,
    {
        SplitWhen { iter: self, pending: None, split }
    }

    fn moving_sum(self, width: usize) -> MovingSum<Self>
    where
        Self::Item: Copy + Add<Output = Self::Item> + Sub<Output = Self::Item>,
    {
        assert!(width > 0, "width must be positive");
        MovingSum { iter: self, width, window: VecDeque::new(), sum: None }
    }
}

impl<I: Iterator> IterRuns for I {}

pub struct Runs<I: Iterator> {
    iter: Peekable<I>,
}

impl<I: Iterator> Iterator for Runs<I>
where
    I::Item: PartialEq,
{
    type Item = (I::Item, usize);

    fn next(&mut self) -> Option<Self::Item> {
        let first = self.iter.next()?;
        let mut len = 1;
        while self.iter.next_if(|x| *x == first).is_some() {
            len += 1;
        }
        Some((first, len))
    }
}

pub struct SplitWhen<I: Iterator, F> {
    iter: I,
    pending: Option<I::Item>,
    split: F,
}

impl<I: Iterator, F: FnMut(&I::Item, &I::Item) -> bool> Iterator for SplitWhen<I, F> {
    type Item = Vec<I::Item>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut last = self.pending.take().or_else(|| self.iter.next())?;
        let mut group = Vec::new();
        for item in self.iter.by_ref() {
            let cut = (self.split)(&last, &item);
            group.push(last);
            if cut {
                self.pending = Some(item);
                return Some(group);
            }
            last = item;
        }
        group.push(last);
        Some(group)
    }
}

pub struct MovingSum<I: Iterator> {
    iter: I,
    width: usize,
    window: VecDeque<I::Item>,
    sum: Option<I::Item>,
}

impl<I: Iterator> Iterator for MovingSum<I>
where
    I::Item: Copy + Add<Output = I::Item> + Sub<Output = I::Item>,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        loop {
            let item = self.iter.next()?;
            let mut sum = self.sum.map_or(item, |s| s + item);
            self.window.push_back(item);
            if self.window.len() > self.width {
                sum = sum - self.window.pop_front()?;
            }
            self.sum = Some(sum);
            if self.window.len() == self.width {
                return Some(sum);
            }
        }
    }
}
