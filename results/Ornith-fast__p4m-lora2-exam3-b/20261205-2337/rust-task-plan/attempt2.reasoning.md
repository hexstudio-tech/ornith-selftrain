The error is in the test file, not my code. The test does `Err(all.clone())` where `all` is presumably a `Vec<String>` and they wrap it in `Err`. Wait, let me look more carefully.

The error says: "no method named `clone` found for enum `PlanError`". So `all` is a `PlanError`. The test does `Err(all.clone())`. That means `all` is a `PlanError` value, and they're cloning it to put it in the `Err` variant.

Wait, but my `PlanError` derives `Clone`? No, I only derived `Debug, PartialEq, Eq`. I need to add `Clone` to the derive.

Let me add `Clone` to the derive.