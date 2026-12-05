The error is that `value.to_string()` requires `T: ToString`. I need to add that bound to the `apply` method. Currently the bound is `T: Clone`. I should add `T: ToString` as well, or combine them.

Let me add `T: ToString` to the apply method's where clause.