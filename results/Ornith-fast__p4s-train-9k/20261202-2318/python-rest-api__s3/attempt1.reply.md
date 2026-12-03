Looking at this task, I need to implement a RESTful API for tracking IOUs among roommates. Let me analyze the requirements:

1. **User object** with `name`, `owes`, `owed_by`, and `balance` fields
2. **GET /users** - list users (optionally filtered, always sorted by name)
3. **POST /add** - create a new user
4. **POST /iou** - record a debt between lender and borrower

Key logic considerations:
- When an IOU is created, the borrower owes the lender, so I need to update both users' records
- Debts between the same pair should be netted out (not double-counted)
- `balance = total owed_by - total owed`

The database is a list of user lists (each user in its own sublist), which is the standard format for this exercise.

rest_api.py
```python
import json


class RestAPI:
    def __init__(self, database=None):
        if database is None:
            database = []
        self.database = database

    def _all_users(self):
        """Flatten the database into a list of all user objects."""
        users = []
        for user_list in self.database:
            for user in user_list:
                users.append(user)
        return users

    def _find_user(self, name):
        """Return the user object with the given name, or None."""
        for user_list in self.database:
            for user in user_list:
                if user["name"] == name:
                    return user
        return None

    def _recompute_balance(self, user):
        """Recalculate balance from the owes/owed_by dictionaries."""
        owed_by_total = sum(user["owed_by"].values(), 0.0)
        owes_total = sum(user["owes"].values(), 0.0)
        user["balance"] = owed_by_total - owes_total

    def _add_owe(self, a, b, amount):
        """Record that user 'a' owes user 'b' the given amount.

        Net against any existing reciprocal debt between the two users so
        that only one direction of the relationship is ever recorded.
        """
        # Update a's perspective: net (a owes b) += amount
        net_a = a["owes"].get(b, 0.0) - a["owed_by"].get(b, 0.0) + amount
        a["owes"].pop(b, None)
        a["owed_by"].pop(b, None)
        if net_a > 0:
            a["owes"][b] = net_a
        elif net_a < 0:
            a["owed_by"][b] = -net_a

        # Update b's perspective: net (b owes a) -= amount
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
            self.database.append([user])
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