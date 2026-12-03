The error is that `HashMap` isn't found in scope. The macro references `HashMap::new()` but the test file doesn't import `std::collections::HashMap`. I need to make the macro use the fully-qualified path `::std::collections::HashMap` so it works regardless of what's imported at the call site.

Let me update the macro to use `::std::collections::HashMap`.