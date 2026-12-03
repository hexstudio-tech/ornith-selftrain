The error is clear: the `database` passed to `RestAPI` is in the format `{"users": [...]}`, so I need to iterate over `database["users"]` rather than `database` directly.

Let me fix the `__init__` method to handle the `database` being a dict with a "users" key.