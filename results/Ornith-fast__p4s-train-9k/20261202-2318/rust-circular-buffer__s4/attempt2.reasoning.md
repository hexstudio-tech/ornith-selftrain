The error is because `vec![None; capacity]` requires `Option<T>: Clone`, but `T` is not necessarily `Clone`. I need to initialize the buffer without relying on `Clone`.

I can use `(0..capacity).map(|_| None).collect()` or `std::iter::repeat_with(|| None).take(capacity).collect()`.

Let me fix the `new` function.