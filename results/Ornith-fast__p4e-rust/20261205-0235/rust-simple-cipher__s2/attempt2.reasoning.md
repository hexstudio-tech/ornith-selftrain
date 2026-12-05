The error is clear: `key` is moved into the tuple before `encode(&key, s)` is called. I need to reorder so that `encode(&key, s)` is called first, then return the tuple.

Let me fix this by calling encode first and storing it, then returning the tuple.