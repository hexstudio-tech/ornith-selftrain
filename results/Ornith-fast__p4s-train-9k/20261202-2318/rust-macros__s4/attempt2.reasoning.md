The error is that `HashMap` is not in scope where the macro is used. The tests use `::std::collections::HashMap` for the type annotations but the macro expands to `HashMap::new()` which needs `HashMap` in scope.

I need to make the macro use the fully qualified path `::std::collections::HashMap` instead of just `HashMap`. This way it works regardless of what's in scope.

Let me update the macro to use `::std::collections::HashMap`.