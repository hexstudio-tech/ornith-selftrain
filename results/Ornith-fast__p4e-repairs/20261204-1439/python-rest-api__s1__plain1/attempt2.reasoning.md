The payload is passed as a JSON string (from `json.dumps`), not a dict. So I need to parse the payload with `json.loads` if it's a string. Let me look at the test:

```python
payload = json.dumps({"lender": "Adam", "borrower": "Bob", "amount": 4.0})
response = api.post("/iou", payload)
```

So `payload` is a string. My code does `payload = payload or {}` which leaves it as a string. Then `payload["lender"]` fails.

I need to parse the payload as JSON if it's a string. Let me handle this.

Also for GET, the payload might be passed as a dict or string. Looking at the test for GET:

```python
response = api.get("/users")
```

No payload there. But there's a get with users filter test:
```python
# {"users":["Adam","Bob"]}
```

Let me check - the payload format for GET /users is `{"users":["Adam","Bob"]}`. Let me handle both string and dict.

Let me write a helper to parse payload.

Also, I still need to fix:
- test_add_user: TypeError string indices (the /add payload is a string too)
- test_get_single_user: AttributeError (probably the /users/<name> endpoint)

Let me look at the errors:
- test_add_user - TypeError: string indices must be integers → payload is a string, need to parse
- test_get_single_user - AttributeError: ... → probably `url.startswith` issue or name parsing

Let me handle payload parsing properly. I'll parse the payload string into a dict.

Let me write a `_parse_payload` helper:

```python
def _parse_payload(self, payload):
    if payload is None:
        return {}
    if isinstance(payload, str):
        return json.loads(payload)
    return payload
```

Then use it in both get and post.

For test_get_single_user, the AttributeError - let me think. The url is `/users/<name>`. My code does `name = url[len("/users/"):]`. That should work. Maybe the AttributeError is because `payload.get("users")` fails when payload is a string? Let me check the get_single_user test.

Actually the error for test_get_single_user was AttributeError before, but now it may have changed. Let me just handle payload parsing and see.

Actually wait, in the current failure list, test_get_single_user still shows AttributeError. Let me think about what could cause AttributeError.

If payload is a string and I call `payload.get("users")`, that would fail because strings don't have `.get`. But for GET /users without payload, `payload = payload or {}` gives `{}`, then `.get("users")` works.

But if the test passes a payload string to get, then `payload or {}` → the string is truthy → `payload.get("users")` → AttributeError.

Hmm, but the get_single_user test probably does `api.get("/users/Adam")` without payload. Let me think about the AttributeError.

Actually, maybe the get_single_user test expects a specific response format. Let me reconsider. The AttributeError might be from something else.

Let me just make the payload parsing robust and handle both cases. Let me rewrite.

Actually, let me reconsider the whole thing. Let me make a clean version:

```python
import json


class RestAPI:
    def __init__(self, database=None):
        self._users = {}

        if database:
            if isinstance(database, dict):
                entries = database.get("users", [])
            else:
                entries = database

            for entry in entries:
                name = entry["name"]
                owes = {}
                owed_by = {}

                for other, amount in entry.get("owes", {}).items():
                    owes[other] = owes.get(other, 0.0) + amount
                for other, amount in entry.get("owed_by", {}).items():
                    owed_by[other] = owed_by.get(other, 0.0) + amount

                for other in list(owes.keys()):
                    if other not in owed_by:
                        continue
                    diff = owes[other] - owed_by[other]
                    if diff > 0:
                        owes[other] = diff
                        del owed_by[other]
                    elif diff < 0:
                        owed_by[other] = -diff
                        del owes[other]
                    else:
                        del owes[other]
                        del owed_by[other]

                self._users[name] = {"owes": owes, "owed_by": owed_by}

    def _user_object(self, name):
        user = self._users[name]
        balance = sum(user["owed_by"].values()) - sum(user["owes"].values())
        return {
            "name": name,
            "owes": dict(user["owes"]),
            "owed_by": dict(user["owed_by"]),
            "balance": balance,
        }

    def _list_response(self, names):
        if names is None:
            names = list(self._users.keys())
        ordered = sorted(names)
        return {"users": [self._user_object(name) for name in ordered]}

    def _record_iou(self, lender, borrower, amount):
        borrower_record = self._users[borrower]
        lender_record = self._users[lender]

        borrower_record["owes"][lender] = (
            borrower_record["owes"].get(lender, 0.0) + amount
        )
        lender_record["owed_by"][borrower] = (
            lender_record["owed_by"].get(borrower, 0.0) + amount
        )

        owed = borrower_record["owes"].get(lender, 0.0)
        owed_by = lender_record["owed_by"].get(borrower, 0.0)
        net = owed - owed_by

        if net > 0:
            borrower_record["owes"][lender] = net
            del lender_record["owed_by"][borrower]
        elif net < 0:
            lender_record["owed_by"][borrower] = -net
            del borrower_record["owes"][lender]
        else:
            borrower_record["owes"].pop(lender, None)
            lender_record["owed_by"].pop(borrower, None)

    @staticmethod
    def _parse_payload(payload):
        if payload is None:
            return {}
        if isinstance(payload, str):
            return json.loads(payload)
        return payload

    def get(self, url, payload=None):
        payload = self._parse_payload(payload)
        if url == "/users":
            return json.dumps(self._list_response(payload.get("users")))
        elif url.startswith("/users/"):
            name = url[len("/users/"):]
            if name in self._users:
                return json.dumps(self._user_object(name))
            raise NotImplementedError("No such user: {}".format(name))
        raise NotImplementedError("Unsupported GET URL: {}".format(url))

    def post(self, url, payload=None):
        payload = self._parse_payload(payload)

        if url == "/add":
            name = payload["user"]
            if name not in self._users:
                self._users[name] = {"owes": {}, "owed_by": {}}
            return json.dumps(self._user_object(name))

        if url == "/iou":
            lender = payload["lender"]
            borrower = payload["borrower"]
            amount = payload["amount"]

            if lender not in self._users or borrower not in self._users:
                raise KeyError("Both lender and borrower must exist.")

            self._record_iou(lender, borrower, amount)
            return json.dumps(self._list_response([lender, borrower]))

        raise NotImplementedError("Unsupported POST URL: {}".format(url))
```

Now, the test_get_single_user AttributeError. Let me think about what the test does. It probably does `api.get("/users/Adam")`. My code handles that. But wait, maybe the test uses a different URL format. Let me think about the AttributeError.

Actually, the AttributeError before was probably because `payload` was a string and `.get` was called on it. But for get_single_user, there's no payload. Hmm.

Wait, let me re-read. The AttributeError for test_get_single_user. Let me think about the URL. Maybe it's `/users/Adam` and `url[len("/users/"):]` works fine. So what's the AttributeError?

Hmm, maybe the test passes the payload as a dict and the URL as `/users/Adam`. Let me not overthink. Let me just handle it and test.

Actually, maybe the AttributeError is `AttributeError: 'NoneType' object has no attribute 'get'` or similar. Let me reconsider.

Actually wait - maybe the get_single_user test is `api.get("/users/Adam")` and my code works. But the error is AttributeError. Let me look more carefully.

Hmm, actually maybe the issue is different. Let me reconsider whether the URL for single user is `/users/<name>`.

Given the table only shows `/users` for GET, but the test is `test_get_single_user`, there must be a way to get a single user. The most natural REST convention is `/users/<name>`.

Let me just go with my implementation and see. But I can't run the tests. Let me think about what AttributeError could occur.

Actually, maybe the test does `api.get("/users/Adam")` and my code works fine, returning a JSON string. But the error shown was from the PREVIOUS run before my last change... no wait, the errors shown are from the current code.

Let me look at the current failure for test_get_single_user: "AttributeError". In my current code:

```python
def get(self, url, payload=None):
    if url == "/users":
        payload = payload or {}
        return json.dumps(self._list_response(payload.get("users")))
    elif url.startswith("/users/"):
        name = url[len("/users/"):]
        if name in self._users:
            return json.dumps(self._user_object(name))
        raise NotImplementedError("No such user: {}".format(name))
    raise NotImplementedError("Unsupported GET URL: {}".format(url))
```

If the test does `api.get("/users/Adam")`, then url.startswith("/users/") is True, name = "Adam", works.

But the AttributeError... maybe the test passes payload as a string to get? No.

Hmm, actually maybe the test for single user uses a different method. Let me reconsider. Maybe the test is:

```python
response = api.get("/users/Adam")
expected = {"users": [user_object]}  # or just the user object?
```

Wait, maybe the single user GET returns just the user object, not wrapped in {"users": [...]}. Or maybe it returns {"users": [user]}.

Actually the AttributeError might come from the payload. Let me reconsider - if the test does `api.get("/users/Adam", some_dict)`, then `payload or {}` gives the dict, `.get("users")` works but is ignored since url != "/users".

I'm confused about the AttributeError. Let me think differently. Maybe the single user endpoint isn't `/users/Adam`. 

Actually, wait. Let me reconsider. Maybe there's no single-user GET endpoint at all, and the test_get_single_user actually tests something else. Let me think about the test name: "test_get_single_user". 

Hmm, maybe it tests `api.get("/users", {"users": ["Adam"]})` to get a single user from the list. That would return `{"users": [user_object]}`.

But then why AttributeError? In my code, `payload = payload or {}` - if payload is a dict, fine. If payload is a string, `.get` fails with AttributeError!

So if the test passes a JSON string as payload:
```python
response = api.get("/users", json.dumps({"users": ["Adam"]}))
```
Then `payload = payload or {}` → payload is a non-empty string (truthy), so `payload.get("users")` → AttributeError!

That's the AttributeError. So I need to parse the payload in get too. My new code with `_parse_payload` handles that.

Great, so my fix should work. Let me finalize.

Let me make sure the _parse_payload handles all cases properly. Yes.

Let me write the final version.