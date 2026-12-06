The error is because `Bucket` doesn't implement `Clone`. I need to add `#[derive(Clone)]` to `Bucket`. Let me add that.

The error messages point to the `bucket.clone()` calls in `tokens()` and `forget_full()`. I need to derive `Clone` on `Bucket`.

Let me add `#[derive(Clone)]` to the `Bucket` struct.