There are two issues:

1. `PatchError("not found")` is being called with a single argument, but `__init__` requires `index` and `reason`. I need to use `_fail` helper or pass proper arguments. The internal `raise PatchError("not found")` calls need to include the index. Let me fix those to use `_fail(index, "not found")`.

2. `test_values_are_not_shared_with_the_patch` failed - this is about copy semantics. Let me think. The issue might be that when I do `_copy.deepcopy` at the start, but then... actually wait, let me look. The test is about values not being shared with the patch. Let me think about what could go wrong.

Actually the issue with `test_values_are_not_shared_with_the_patch` - when we add a value from the patch, we should deepcopy it so that later mutations to the patch's value don't affect the document, and vice versa. Let me check.

Actually, let me reconsider. The problem is that when we do `_add`, we insert `value` directly from the patch. If the test then mutates the document's value, it would also affect the patch's value (since they're the same object). Or if the test mutates the patch value. To be safe, we should deepcopy the value when adding.

Let me fix both issues.

For issue 1, replace all `raise PatchError("not found")` and `raise PatchError("invalid path")` inside helper functions with `_fail(index, "...")`. But `_parse_path` doesn't have index. Let me handle that.

Actually `_parse_path` raises `invalid path` but doesn't have index. I need to propagate index. Let me restructure.

Let me make `_parse_path` raise a special exception or pass index through. Actually, the cleanest is to have `_parse_path` raise `PatchError` with a placeholder index, but that's messy. 

Alternative: I can catch the error and re-raise with index. Or I can pass index to `_parse_path`.

Let me think about the cleanest approach. The `invalid path` error needs an index too. Let me make `_parse_path` raise `PatchError` with index -1 or something, then catch and re-raise. Actually simpler: pass index to `_parse_path`.

Hmm, but `_parse_index` also raises. Let me just make all the internal raises use `_fail` with the index passed down.

Let me restructure so index flows through. Actually, the simplest fix: in `_apply_op`, wrap the calls in try/except to add index. But that's hacky.

Let me just pass index to `_parse_path` and `_parse_index`.

Actually, let me reconsider the whole design. Let me make helper functions that take index.

Let me rewrite:

```python
def _parse_path(path, index):
    if path == "":
        return []
    if not isinstance(path, str) or not path.startswith("/"):
        _fail(index, "invalid path")
    return [_decode_token(t) for t in path.split("/")[1:]]
```

And `_parse_index` already takes index.

Then in `_add`, `_remove`, etc., pass index to `_parse_path`.

Let me rewrite the whole file cleanly.

For issue 2 (values not shared), I'll deepcopy the value in `_add`.

Let me rewrite.