The error is clear: in `_add_owe`, I'm using the user object `b` as a dict key, but the `owes`/`owed_by` dictionaries are keyed by **user names** (strings). I need to use `b["name"]` as the key.

rest_api.py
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
            # The borrower owes the lender 'amount'.
            self._add_owe(borrower, lender, amount)
            users = sorted([lender, borrower], key=lambda u: u["name"])
            return json.dumps({"users": users})

        return None
```