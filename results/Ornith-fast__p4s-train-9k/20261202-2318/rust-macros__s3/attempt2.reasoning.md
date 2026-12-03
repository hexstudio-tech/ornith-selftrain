The error is that `HashMap` is not in scope inside the macro expansion. The test code uses `::std::collections::HashMap` for the type annotation, but the macro itself references `HashMap::new()` without a path.

I need to make the macro use the fully-qualified path `::std::collections::HashMap::new()` so it works regardless of what's imported in the caller's scope.

Let me update the macro to use `::std::collections::HashMap`.