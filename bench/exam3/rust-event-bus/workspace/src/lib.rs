#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Continue,
    Stop,
    Unsubscribe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Id(u64);

pub struct Bus<E> {
    _todo: std::marker::PhantomData<E>,
}

impl<E> Bus<E> {
    pub fn new() -> Self {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    pub fn unsubscribe(&mut self, id: Id) -> bool {
        todo!()
    }

    pub fn publish(&mut self, event: &E) -> usize {
        todo!()
    }
}
