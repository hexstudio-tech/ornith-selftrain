The test passes `database` as a dict with a `"users"` key, not a list. So I need to handle `database["users"]` instead of iterating over `database` directly.

Let me fix the `__init__` method.