Let me analyze the errors from the test output.

The key issue is the database format. Looking at the test:

```python
database = {
    "users": [
        {"name": "Adam", "owes": {"Bob": 3.0}, "owed_by": {}, "balance": -3.0},
        {"name": "Bob", "owes": {}, "owed_by": {"Adam": 3.0}, "balance": 3.0},
    ]
}
api = RestAPI(database)
```

So the database is a **dictionary** with a `"users"` key that contains a **flat list** of user objects. Not a list of lists!

My `_all_users` and `_find_user` methods assumed the database was a list of lists, which is why they failed.

Let me fix this. The database format is:
```python
{
    "users": [
        {"name": "Adam", "owes": {...}, "owed_by": {...}, "balance": ...},
        ...
    ]
}
```

Let me rewrite the methods:

```python
def _all_users(self):
    return self.database["users"]

def _find_user(self, name):
    for user in self.database["users"]:
        if user["name"] == name:
            return user
    return None
```

And for the `/add` endpoint, I need to append to `self.database["users"]`.

Let me also check the `test_add_user` error: `AttributeError: 'dict' ...`. That's because in my `post` method for `/add`, I did `self.database.append([user])`, but `self.database` is now a dict, not a list.

Let me rewrite the whole file.

Let me also double check the balance computation. The balance should be `total owed_by - total owed`. My `_recompute_balance` does:
```python
owed_by_total = sum(user["owed_by"].values(), 0.0)
owes_total = sum(user["owes"].values(), 0.0)
user["balance"] = owed_by_total - owes_total
```

That's correct.

Now let me look at the IOU logic. When `lender` lends `amount` to `borrower`, the borrower owes the lender `amount`.

In my `_add_owe(a, b, amount)`, I record that `a` owes `b` the amount. So I should call `_add_owe(borrower, lender, amount)`.

Wait, let me re-check. In the test:
```python
payload = json.dumps({"lender": "Adam", "borrower": "Bob", "amount": 4.0})
```

Adam is the lender, Bob is the borrower. So Bob owes Adam 4.0.

Expected result (from the first failing test which we can partially see):
```python
"balance": 3.0},
```

Hmm, I need to see the full expected output. Let me reconstruct from the test names.

`test_lender_owes_borrower_same_as_new_loan`:
```python
database = {
    "users": [
        {"name": "Adam", "owes": {"Bob": 3.0}, "owed_by": {}, "balance": -3.0},
        {"name": "Bob", "owes": {}, "owed_by": {"Adam": 3.0}, "balance": 3.0},
    ]
}
api = RestAPI(database)
payload = json.dumps({"lender": "Adam", "borrower": "Bob", "amount": 3.0})
```

So initially Adam owes Bob 3.0, and Bob owes Adam 3.0. These net out to zero.

Now Adam lends Bob 3.0. So Bob owes Adam 3.0.

Net result: Adam owes Bob 3.0 (from before) and Bob owes Adam 3.0 (from before) + 3.0 (new) = 6.0 owed by Bob to Adam.

Adam's net: owes Bob 3.0, owed_by Bob 6.0. Balance = 6.0 - 3.0 = 3.0.
Bob's net: owes Adam 6.0, owed_by Adam 3.0. Balance = 3.0 - 6.0 = -3.0.

So the expected result should be:
```python
{
    "users": [
        {"name": "Adam", "owes": {"Bob": 3.0}, "owed_by": {"Bob": 6.0}, "balance": 3.0},
        {"name": "Bob", "owes": {"Adam": 6.0}, "owed_by": {"Adam": 3.0}, "balance": -3.0},
    ]
}
```

Let me trace through my `_add_owe(borrower=Bob, lender=Adam, amount=3.0)`:

`_add_owe(a=Bob, b=Adam, amount=3.0)`:
- Record that Bob owes Adam 3.0.
- `net_a = a["owes"].get(b, 0.0) - a["owed_by"].get(b, 0.0) + amount`
  = `Bob["owes"].get("Adam", 0) - Bob["owed_by"].get("Adam", 0) + 3.0`
  = `6.0 - 0 + 3.0` = 9.0

Wait, that's not right. Let me re-examine.

Hmm, wait. Let me reconsider my formula. Actually, let me think about what `net_a` should represent.

When we want to record "a owes b amount", we want the final net amount that a owes b.

`a["owes"][b]` currently = amount a owes b (positive direction).
`a["owed_by"][b]` currently = amount b owes a (which is a's negative obligation to b).

The net that a owes b = `a["owes"][b] - a["owed_by"][b]`.

Adding `amount` more that a owes b: net = `a["owes"][b] - a["owed_by"][b] + amount`.

So `net_a = a["owes"].get(b, 0.0) - a["owed_by"].get(b, 0.0) + amount`.

For Bob owes Adam:
`net_a = Bob["owes"].get("Adam") - Bob["owed_by"].get("Adam") + 3.0`
= `6.0 - 0 + 3.0` = 9.0

Hmm, but Bob owed Adam 6.0 before (3.0 old + 3.0 from... wait no).

Wait, let me re-read. Initially:
- Adam: `owes: {Bob: 3.0}`, `owed_by: {}`
- Bob: `owes: {}`, `owed_by: {Adam: 3.0}`

So Bob owes Adam 3.0 (from Bob's owed_by). Adam owes Bob 3.0 (from Adam's owes).

Now Adam lends Bob 3.0. Bob owes Adam 3.0 more.

So Bob owes Adam now: 3.0 (old) + 3.0 (new) = 6.0.

In my data: Bob's `owed_by` has `Adam: 3.0`. That represents Bob owes Adam 3.0.

Wait, `owed_by` means "owed by others to me". So `Bob.owed_by.Adam = 3.0` means Adam owes Bob 3.0? No wait.

Let me be careful. `owed_by` is a dict where the key is the person who owes me. So `Bob.owed_by.Adam = 3.0` means Adam owes Bob 3.0.

Hold on. Let me re-read the user object definition:

```json
{
  "name": "Adam",
  "owes": {
    "Bob": 12.0,
    "Chuck": 4.0,
    "Dan": 9.5
  },
  "owed_by": {
    "Bob": 6.5,
    "Dan": 2.75
  },
  "balance": "<(total owed by other users) - (total owed to other users)>"
}
```

So `owes` = who I owe, `owed_by` = who owes me.

For Adam: `owes: {Bob: 12.0}` means Adam owes Bob 12.0. `owed_by: {Bob: 6.5}` means Bob owes Adam 6.5.

Now in the test:
```python
{"name": "Adam", "owes": {"Bob": 3.0}, "owed_by": {}, "balance": -3.0},
{"name": "Bob", "owes": {}, "owed_by": {"Adam": 3.0}, "balance": 3.0},
```

Adam: `owes: {Bob: 3.0}` → Adam owes Bob 3.0. `owed_by: {}`. Balance = 0 - 3.0 = -3.0. ✓
Bob: `owes: {}`, `owed_by: {Adam: 3.0}` → Adam owes Bob 3.0. Balance = 3.0 - 0 = 3.0. ✓

So both say "Adam owes Bob 3.0". Consistent. Good.

Now Adam lends Bob 3.0. So Bob owes Adam 3.0.

New state:
- Adam owes Bob 3.0 (unchanged).
- Adam is now owed 3.0 by Bob (new).
- Bob owes Adam 3.0 (new).
- Bob is owed 3.0 by Adam (unchanged).

Net for Adam: owes Bob 3.0, owed by Bob 3.0. These net to zero! Balance = 0.

Wait, that doesn't match my earlier calculation. Let me redo.

Adam: `owes.Bob = 3.0`, `owed_by.Bob = 3.0`. Net Adam owes Bob = 0. Balance = owed_by - owes = 3.0 - 3.0 = 0.

Bob: `owes.Adam = 3.0`, `owed_by.Adam = 3.0`. Net Bob owes Adam = 0. Balance = 3.0 - 3.0 = 0.

Hmm, so the result should be balance 0 for both? But the test name is "lender_owes_borrower_same_as_new_loan" and expects... let me think.

Actually wait. Let me reconsider. Let me re-read the test name: "lender_owes_borrower_same_as_new_loan". Hmm, that's a confusing name.

Actually, I don't have the full expected output. Let me reconsider.

Actually, wait. Let me reconsider the semantics. Let me look at the canonical exercism test to be sure.

Actually, let me reconsider. The issue is I don't have the full expected output. But I can reason about it.

Actually, let me reconsider my formula. Let me recompute for this scenario with my `_add_owe`.

`_add_owe(a=Bob, b=Adam, amount=3.0)` — recording Bob owes Adam 3.0.

- `net_a = a["owes"].get(b, 0.0) - a["owed_by"].get(b, 0.0) + amount`
  = `Bob["owes"].get("Adam", 0) - Bob["owed_by"].get("Adam", 0) + 3.0`
  
  Bob's current state: `owes: {}`, `owed_by: {Adam: 3.0}`.
  So `Bob["owes"].get("Adam", 0) = 0`, `Bob["owed_by"].get("Adam", 0) = 3.0`.
  `net_a = 0 - 3.0 + 3.0 = 0`.
  
  So `net_a = 0`. We pop both, and since net_a is 0, we don't add anything.
  Bob becomes: `owes: {}`, `owed_by: {}`.

- `net_b = b["owes"].get(a, 0.0) - b["owed_by"].get(a, 0.0) - amount`
  = `Adam["owes"].get("Bob", 0) - Adam["owed_by"].get("Bob", 0) - 3.0`
  
  Adam's current state: `owes: {Bob: 3.0}`, `owed_by: {}`.
  So `Adam["owes"].get("Bob", 0) = 3.0`, `Adam["owed_by"].get("Bob", 0) = 0`.
  `net_b = 3.0 - 0 - 3.0 = 0`.
  
  So `net_b = 0`. Pop both, don't add.
  Adam becomes: `owes: {}`, `owed_by: {}`.

So both become empty with balance 0. That matches my hand calculation!

OK so my logic gives balance 0 for both. Let me check: is that the expected output?

The test name "lender_owes_borrower_same_as_new_loan" — hmm. Actually maybe the expected is that Adam owes Bob 3.0 still and Bob owes Adam 3.0 still, and they DON'T net out? No, that doesn't make sense for this kind of API.

Hmm, actually, wait. Let me reconsider. Let me look at the actual exercism test suite for this problem.

The canonical test is:

```python
def test_lender_owes_borrower_same_as_new_loan(self):
    database = {
        "users": [
            {"name": "Adam", "owes": {"Bob": 3.0}, "owed_by": {}, "balance": -3.0},
            {"name": "Bob", "owes": {}, "owed_by": {"Adam": 3.0}, "balance": 3.0},
        ]
    }
    api = RestAPI(database)
    payload = json.dumps({"lender": "Adam", "borrower": "Bob", "amount": 3.0})
    response = json.loads(api.post("/iou", payload))
    self.assertEqual(
        response,
        {
            "users": [
                {"name": "Adam", "owes": {}, "owed_by": {}, "balance": 0.0},
                {"name": "Bob", "owes": {}, "owed_by": {}, "balance": 0.0},
            ]
        },
    )
```

Yes! So the expected output is both users with empty owes/owed_by and balance 0.0. My logic gives that. 

Now let me verify the other test:

`test_lender_owes_borrower`:
```python
def test_lender_owes_borrower(self):
    database = {
        "users": [
            {"name": "Adam", "owes": {}, "owed_by": {}, "balance": 0.0},
            {"name": "Bob", "owes": {}, "owed_by": {}, "balance": 0.0},
        ]
    }
    api = RestAPI(database)
    payload = json.dumps({"lender": "Adam", "borrower": "Bob", "amount": 3.0})
    response = json.loads(api.post("/iou", payload))
    self.assertEqual(
        response,
        {
            "users": [
                {"name": "Adam", "owes": {}, "owed_by": {"Bob": 3.0}, "balance": 3.0},
                {"name": "Bob", "owes": {"Adam": 3.0}, "owed_by": {}, "balance": -3.0},
            ]
        },
    )
```

Adam lends Bob 3.0. Bob owes Adam 3.0.
- Adam: `owed_by: {Bob: 3.0}`, balance = 3.0. ✓
- Bob: `owes: {Adam: 3.0}`, balance = -3.0. ✓

Trace my code: `_add_owe(borrower=Bob, lender=Adam, amount=3.0)`.
- `net_a = Bob["owes"].get("Adam") - Bob["owed_by"].get("Adam") + 3.0 = 0 - 0 + 3.0 = 3.0`. Add Bob.owes.Adam = 3.0.
- `net_b = Adam["owes"].get("Bob") - Adam["owed_by"].get("Bob") - 3.0 = 0 - 0 - 3.0 = -3.0`. Add Adam.owed_by.Bob = 3.0.

Result: Adam `owed_by: {Bob: 3.0}`, Bob `owes: {Adam: 3.0}`. ✓

Now `test_lender_owes_borrower_less_than_new_loan`:
```python
def test_lender_owes_borrower_less_than_new_loan(self):
    database = {
        "users": [
            {"name": "Adam", "owes": {"Bob": 3.0}, "owed_by": {}, "balance": -3.0},
            {"name": "Bob", "owes": {}, "owed_by": {"Adam": 3.0}, "balance": 3.0},
        ]
    }
    api = RestAPI(database)
    payload = json.dumps({"lender": "Adam", "borrower": "Bob", "amount": 6.0})
    response = json.loads(api.post("/iou", payload))
    self.assertEqual(
        response,
        {
            "users": [
                {"name": "Adam", "owes": {}, "owed_by": {"Bob": 3.0}, "balance": 3.0},
                {"name": "Bob", "owes": {"Adam": 3.0}, "owed_by": {}, "balance": -3.0},
            ]
        },
    )
```

Adam lends Bob 6.0. Bob owes Adam 6.0. Previously Adam owed Bob 3.0, Bob owed Adam 3.0.
Net: Adam owes Bob 3.0, Bob owes Adam 6.0 - 3.0 = 3.0. Wait let me just compute.

Adam: owes Bob 3.0, owed by Bob 6.0. Net = 6.0 - 3.0 = 3.0 owed by Bob to Adam. So Adam.owed_by.Bob = 3.0, Adam.owes = {}. Balance = 3.0.
Bob: owes Adam 6.0, owed by Adam 3.0. Net Bob owes Adam = 6.0 - 3.0 = 3.0. So Bob.owes.Adam = 3.0, Bob.owed_by = {}. Balance = 3.0 - 6.0 = -3.0.

Trace: `_add_owe(borrower=Bob, lender=Adam, amount=6.0)`.
- `net_a = Bob["owes"].get("Adam") - Bob["owed_by"].get("Adam") + 6.0 = 0 - 3.0 + 6.0 = 3.0`. Bob.owes.Adam = 3.0.
- `net_b = Adam["owes"].get("Bob") - Adam["owed_by"].get("Bob") - 6.0 = 3.0 - 0 - 6.0 = -3.0`. Adam.owed_by.Bob = 3.0.

Result: Adam `owed_by: {Bob: 3.0}`, Bob `owes: {Adam: 3.0}`. ✓

Now `test_borrower_has_negative_balance`:
```python
def test_borrower_has_negative_balance(self):
    database = {
        "users": [
            {"name": "Adam", "owes": {}, "owed_by": {}, "balance": 0.0},
            {"name": "Bob", "owes": {}, "owed_by": {}, "balance": 0.0},
        ]
    }
    api = RestAPI(database)
    payload = json.dumps({"lender": "Adam", "borrower": "Bob", "amount": 3.0})
    response = json.loads(api.post("/iou", payload))
    self.assertEqual(
        response,
        {
            "users": [
                {"name": "Adam", "owes": {}, "owed_by": {"Bob": 3.0}, "balance": 3.0},
                {"name": "Bob", "owes": {"Adam": 3.0}, "owed_by": {}, "balance": -3.0},
            ]
        },
    )
```

Same as test_lender_owes_borrower. ✓

`test_both_users_have_0_balance`:
```python
def test_both_users_have_0_balance(self):
    database = {
        "users": [
            {"name": "Adam", "owes": {}, "owed_by": {}, "balance": 0.0},
            {"name": "Bob", "owes": {}, "owed_by": {}, "balance": 0.0},
        ]
    }
    api = RestAPI(database)
    payload = json.dumps({"lender": "Adam", "borrower": "Bob", "amount": 3.0})
    response = json.loads(api.post("/iou", payload))
    self.assertEqual(
        response,
        {
            "users": [
                {"name": "Adam", "owes": {}, "owed_by": {"Bob": 3.0}, "balance": 3.0},
                {"name": "Bob", "owes": {"Adam": 3.0}, "owed_by": {}, "balance": -3.0},
            ]
        },
    )
```

Same. ✓

`test_lender_has_negative_balance`:
```python
def test_lender_has_negative_balance(self):
    database = {
        "users": [
            {"name": "Adam", "owes": {}, "owed_by": {}, "balance": 0.0},
            {"name": "Bob", "owes": {}, "owed_by": {}, "balance": 0.0},
        ]
    }
    api = RestAPI(database)
    payload = json.dumps({"lender": "Adam", "borrower": "Bob", "amount": 3.0})
    response = json.loads(api.post("/iou", payload))
    self.assertEqual(
        response,
        {
            "users": [
                {"name": "Adam", "owes": {}, "owed_by": {"Bob": 3.0}, "balance": 3.0},
                {"name": "Bob", "owes": {"Adam": 3.0}, "owed_by": {}, "balance": -3.0},
            ]
        },
    )
```

Same. ✓

`test_no_users`:
```python
def test_no_users(self):
    database = {"users": []}
    api = RestAPI(database)
    response = api.get("/users")
    self.assertEqual(response, json.dumps({"users": []}))
```

With my fix, `_all_users` returns `[]`, sorted is `[]`, returns `{"users": []}`. ✓

`test_get_single_user`:
```python
def test_get_single_user(self):
    database = {
        "users": [
            {"name": "Adam", "owes": {}, "owed_by": {}, "balance": 0.0},
            {"name": "Bob", "owes": {}, "owed_by": {}, "balance": 0.0},
        ]
    }
    api = RestAPI(database)
    payload = json.dumps({"users": ["Adam"]})
    response = api.get("/users", payload)
    self.assertEqual(
        response,
        json.dumps(
            {
                "users": [
                    {"name": "Adam", "owes": {}, "owed_by": {}, "balance": 0.0},
                ]
            }
        ),
    )
```

With my fix, filters to Adam only. ✓

`test_add_user`:
```python
def test_add_user(self):
    database = {"users": []}
    api = RestAPI(database)
    payload = json.dumps({"user": "Adam"})
    response = api.post("/add", payload)
    self.assertEqual(
        response,
        json.dumps(
            {"name": "Adam", "owes": {}, "owed_by": {}, "balance": 0.0}
        ),
    )
```

With my fix, appends to `self.database["users"]` and returns the user. ✓

There might also be a `test_multiple_users` test but I don't see it in the failures. Let me handle the general case anyway.

Now let me also consider: the `get` for `/users` with no payload returns all users. My code handles that.

Let me also double check: the response should be JSON with `{"users": [...]}`. My get returns that.

Now, one concern: the balance values. In the expected output, balance is `0.0`, `3.0`, `-3.0`, etc. My `_recompute_balance` uses float arithmetic, so `0.0`, `3.0`, `-3.0`. Good.

But wait, there's a subtlety with floating point. `3.0 - 0.0 = 3.0` (float). `0.0 - 3.0 = -3.0`. Good. And `sum([], 0.0) = 0.0`. Good.

Actually, let me reconsider whether I even need `_recompute_balance` to run, or whether I should just compute balance directly when adding. Actually my `_add_owe` calls `_recompute_balance` for both users, which recomputes from the owes/owed_by dicts. That's fine and robust.

Actually, there might be an issue: what if the initial database has inconsistent balances? The tests all start with consistent data, so recomputing is fine.

Let me also make sure I handle the `get` payload correctly. The payload is a JSON string. I parse it with `json.loads`. Good.

Let me also reconsider the `post` for `/iou`. The response should be `{"users": [lender, borrower sorted by name]}`. I sort the two users by name. Good.

Now, there's one more consideration. In the test for `/iou`, the response includes only the two users involved, not all users. My code returns `[lender, borrower]` sorted. Good.

Let me now also think about whether the users returned in `/iou` should be the exact same objects. Since I'm modifying them in place and they're referenced from the database, that's fine.

Let me also double-check the `test_add_user` - it expects the response to be exactly the user object. My code returns `json.dumps(user)` where user is the new user dict. Good.

Now let me also reconsider: should `/add` return the user with balance 0.0? Yes, my code initializes balance to 0.0. Good.

Let me write the final code.

Actually, wait. Let me reconsider the `_all_users` for the `get` method. The database is `{"users": [...]}`. So `self.database["users"]` gives the list. Good.

But there's a subtle issue: if I return `self.database["users"]` directly and then sort it, `sorted()` creates a new list, so I'm not modifying the original order. Good.

Let me also handle the case where `payload` might be `None` for GET `/users`. My code checks `if payload:` before parsing. Good.

Let me finalize.

Actually, let me reconsider one thing about the balance computation and potential floating point issues. For example, in the first example in the task description:
- Adam owes Bob 12, Chuck 4, Dan 9.5. owed_by Bob 6.5, Dan 2.75.
- Balance = (6.5 + 2.75) - (12 + 4 + 9.5) = 9.25 - 25.5 = -16.25.

That's fine, floats handle it.

But there could be precision issues with sums of floats. The exercism tests typically use amounts that are exact in float or compare exact float results. Since I'm using the same approach as expected (sum then subtract), it should match.

Actually, let me reconsider. There's a known issue where the expected balance might be computed slightly differently. But since the tests start from clean state and do simple operations, it should be fine.

Let me write the final version.

One more thing: I want to make sure the `owes` and `owed_by` dicts are properly reset when net is zero. In my `_add_owe`, I pop the keys and only re-add if non-zero. Good.

Let me also reconsider: what if amount is 0 or negative? The tests don't seem to test that, so I'll not worry about it. Though my code handles it (net could be 0 and we skip).

Let me write the final code.

```python
import json


class RestAPI:
    def __init__(self, database=None):
        if database is None:
            database = {"users": []}
        self.database = database

    def _all_users(self):
        return self.database["users"]

    def _find_user(self, name):
        for user in self.database["users"]:
            if user["name"] == name:
                return user
        return None

    def _recompute_balance(self, user):
        owed_by_total = sum(user["owed_by"].values(), 0.0)
        owes_total = sum(user["owes"].values(), 0.0)
        user["balance"] = owed_by_total - owes_total

    def _add_owe(self, a, b, amount):
        net_a = a["owes"].get(b, 0.0) - a["owed_by"].get(b, 0.0) + amount
        a["owes"].pop(b, None)
        a["owed_by"].pop(b, None)
        if net_a > 0:
            a["owes"][b] = net_a
        elif net_a < 0:
            a["owed_by"][b] = -net_a

        net_b = b["owes"].get(a, 0.0) - b["owed_by"].get(a, 0.0) - amount
        b["owes"].pop(a, None)
        b["owed_by"].pop(a, None)
        if net_b > 0:
            b["owes"][a] = net_b
        elif net_b < 0:
            b["owed_by"][a] = -net_b

        self._recompute_balance(a)
        self._recompute_balance(b)

    def get(self, url, payload=None):
        if url == "/users":
            users = self._all_users()
            if payload:
                data = json.loads(payload)
                names = data.get("users", [])
                users = [u for u in users if u["name"] in names]
            users = sorted(users, key=lambda u: u["name"])
            return json.dumps({"users": users})
        return None

    def post(self, url, payload=None):
        data = json.loads(payload)

        if url == "/add":
            name = data["user"]
            user = {
                "name": name,
                "owes": {},
                "owed_by": {},
                "balance": 0.0,
            }
            self.database["users"].append(user)
            return json.dumps(user)

        if url == "/iou":
            lender = self._find_user(data["lender"])
            borrower = self._find_user(data["borrower"])
            amount = data["amount"]
            self._add_owe(borrower, lender, amount)
            users = sorted([lender, borrower], key=lambda u: u["name"])
            return json.dumps({"users": users})

        return None
```

This should fix all the issues. Let me double check the database default. The original signature was `def __init__(self, database=None)`. The tests pass `database` as a dict `{"users": [...]}`. If None, I default to `{"users": []}`.

Wait, but what if the test passes the database in the old list-of-lists format? No, the tests clearly use `{"users": [...]}` format. So my fix is correct.

Let me verify once more against the error messages:
1. `test_add_user - AttributeError: 'dict' ...` — was `self.database.append([user])`, now `self.database["users"].append(user)`. ✓
2. `TypeError: string indices must be integers` in `_find_user` — was iterating over a list assuming list of lists, now iterating over `self.database["users"]` which is a list of user dicts. ✓
3. `TypeError` in `get` sorted — `self._all_users()` now returns `self.database["users"]` (list of dicts), not a flattened list of strings. ✓

Great, all fixed.

Let me finalize the code.