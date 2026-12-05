The error is clear now. In my `_add_owe` method, I'm using `a["owes"].get(b, 0.0)` where `b` is the entire user dict, but I should be using the user's name (`b["name"]`) as the key.

Let me fix this. The `owes` and `owed_by` dictionaries are keyed by user names (strings), not by user objects.

Let me rewrite `_add_owe` correctly:

```python
def _add_owe(self, a, b, amount):
    """Record that user 'a' owes user 'b' the given amount.

    Net against any existing reciprocal debt between the two users so
    that only one direction of the relationship is ever recorded.
    """
    a_name = a["name"]
    b_name = b["name"]

    # Update a's perspective: net (a owes b) += amount
    net_a = a["owes"].get(b_name, 0.0) - a["owed_by"].get(b_name, 0.0) + amount
    a["owes"].pop(b_name, None)
    a["owed_by"].pop(b_name, None)
    if net_a > 0:
        a["owes"][b_name] = net_a
    elif net_a < 0:
        a["owed_by"][b_name] = -net_a

    # Update b's perspective: net (b owes a) -= amount
    net_b = b["owes"].get(a_name, 0.0) - b["owed_by"].get(a_name, 0.0) - amount
    b["owes"].pop(a_name, None)
    b["owed_by"].pop(a_name, None)
    if net_b > 0:
        b["owes"][a_name] = net_b
    elif net_b < 0:
        b["owed_by"][a_name] = -net_b

    self._recompute_balance(a)
    self._recompute_balance(b)
```

This should fix the issue.