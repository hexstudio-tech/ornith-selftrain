The issue is `vec![None; capacity]` requires `Option<T>: Clone`. Since `T` isn't `Clone`, I need a different way to create the vector. I'll use `std::iter::repeat_with(|| None).take(capacity).collect()`.

Let me fix that.