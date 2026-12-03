Looking at this task, I need to implement a RESTful API for tracking IOUs among roommates. Let me analyze the requirements:

1. **User objects** with `owes`, `owed_by`, and `balance` fields
2. **GET /users** - list users (all or specific)
3. **POST /add** - create a user
4. **POST /iou** - record a loan with netting (so repaying a loan clears the debt)

Key insight: When repaying a loan, the mutual debt between two people must net out to zero (otherwise a loan repaid would double the debt). I'll implement netting logic.

rest_api.py
```python
import json


class RestAPI:
    def __init__(self, database=None):
        # Internal storage: name -> {"name", "owes": {}, "owed_by": {}}
        self._users = {}
        if database:
            for entry in database:
                self._users[entry["name"]] = {
                    "name": entry["name"],
                    "owes": dict(entry.get("owes", {})),
                    "owed_by": dict(entry.get("owed_by", {})),
                }

    def _user_object(self, name):
        user = self._users[name]
        owed_total = sum(user["owed_by"].values())
        owes_total = sum(user["owes"].values())
        return {
            "name": user["name"],
            "owes": dict(user["owes"]),
            "owed_by": dict(user["owed_by"]),
            "balance": owed_total - owes_total,
        }

    def _ensure_user(self, name):
        if name not in self._users:
            self._users[name] = {"name": name, "owes": {}, "owed_by": {}}
        return self._users[name]

    def _net_pair(self, name_a, name_b):
        """Net out the mutual debt between two users so only the
        outstanding direction/amount remains."""
        a = self._users[name_a]
        b = self._users[name_b]

        owes_a_to_b = a["owes"].get(name_b, 0.0)  # a owes b
        owes_b_to_a = b["owes"].get(name_a, 0.0)  # b owes a

        if owes_a_to_b > owes_b_to_a:
            diff = owes_a_to_b - owes_b_to_a
            a["owes"][name_b] = diff
            b["owed_by"][name_a] = diff
            b["owes"].pop(name_a, None)
            a["owed_by"].pop(name_b, None)
        elif owes_b_to_a > owes_a_to_b:
            diff = owes_b_to_a - owes_a_to_b
            b["owes"][name_a] = diff
            a["owed_by"][name_b] = diff
            a["owes"].pop(name_b, None)
            b["owed_by"].pop(name_a, None)
        else:
            a["owes"].pop(name_b, None)
            b["owes"].pop(name_a, None)
            a["owed_by"].pop(name_b, None)
            b["owed_by"].pop(name_a, None)

    def get(self, url, payload=None):
        if url == "/users":
            if payload:
                names = json.loads(payload)["users"]
            else:
                names = list(self._users.keys())
            users = [self._user_object(name) for name in names]
            users.sort(key=lambda u: u["name"])
            return json.dumps({"users": users})
        return None

    def post(self, url, payload=None):
        if url == "/add":
            name = json.loads(payload)["user"]
            self._ensure_user(name)
            return json.dumps(self._user_object(name))

        if url == "/iou":
            data = json.loads(payload)
            lender = data["lender"]
            borrower = data["borrower"]
            amount = data["amount"]

            l = self._ensure_user(lender)
            b = self._ensure_user(borrower)

            # borrower now owes lender `amount`
            b["owes"][lender] = b["owes"].get(lender, 0.0) + amount
            l["owed_by"][borrower] = l["owed_by"].get(borrower, 0.0) + amount

            # reconcile the two users' mutual balances
            self._net_pair(lender, borrower)

            users = [self._user_object(lender), self._user_object(borrower)]
            users.sort(key=lambda u: u["name"])
            return json.dumps({"users": users})

        return None
```