The issue is that the test passes the database as a dict with a `"users"` key (e.g., `{"users": [...]}`), not as a list directly. I need to extract the users list from the `"users"` key.

rest_api.py
```python
import json


class RestAPI:
    def __init__(self, database=None):
        if database is None:
            database = []
        # The database is a dict with a "users" key containing the list
        users = database.get("users", []) if isinstance(database, dict) else database
        # Keep a working copy of the database
        self._database = [dict(user) for user in users]

    def _find_user(self, name):
        for user in self._database:
            if user["name"] == name:
                return user
        return None

    def _user_to_json(self, user):
        return {
            "name": user["name"],
            "owes": user["owes"],
            "owed_by": user["owed_by"],
            "balance": user["balance"],
        }

    def _balance(self, user):
        return round(
            sum(user["owed_by"].values()) - sum(user["owes"].values()), 2
        )

    def _net(self, user):
        """Remove reciprocal debts so only one direction remains."""
        for name in list(user["owes"].keys()):
            if name in user["owed_by"]:
                owes = user["owes"][name]
                owed_by = user["owed_by"][name]
                if owes > owed_by:
                    user["owes"][name] = round(owes - owed_by, 2)
                    del user["owed_by"][name]
                elif owed_by > owes:
                    user["owed_by"][name] = round(owed_by - owes, 2)
                    del user["owes"][name]
                else:
                    del user["owes"][name]
                    del user["owed_by"][name]

    def _update_user(self, user):
        self._net(user)
        user["balance"] = self._balance(user)

    def get(self, url, payload=None):
        if url != "/users":
            raise ValueError("Unknown URL: {}".format(url))

        data = json.loads(payload) if payload else {}
        users = data.get("users")

        if users is None:
            selected = self._database
        else:
            selected = [self._find_user(u) for u in users]
            selected = [u for u in selected if u is not None]

        selected = sorted(selected, key=lambda u: u["name"])
        result = {"users": [self._user_to_json(u) for u in selected]}
        return json.dumps(result)

    def post(self, url, payload=None):
        data = json.loads(payload) if payload else {}

        if url == "/add":
            name = data["user"]
            if self._find_user(name) is not None:
                raise ValueError("User already exists: {}".format(name))
            user = {
                "name": name,
                "owes": {},
                "owed_by": {},
                "balance": 0.0,
            }
            self._database.append(user)
            return json.dumps(self._user_to_json(user))

        if url == "/iou":
            lender = self._find_user(data["lender"])
            borrower = self._find_user(data["borrower"])
            if lender is None:
                raise ValueError("Unknown lender: {}".format(data["lender"]))
            if borrower is None:
                raise ValueError("Unknown borrower: {}".format(data["borrower"]))

            amount = data["amount"]

            # borrower now owes lender `amount`
            borrower["owes"][lender["name"]] = round(
                borrower["owes"].get(lender["name"], 0.0) + amount, 2
            )
            # lender is owed `amount` by borrower
            lender["owed_by"][borrower["name"]] = round(
                lender["owed_by"].get(borrower["name"], 0.0) + amount, 2
            )

            self._update_user(lender)
            self._update_user(borrower)

            result = sorted(
                [lender, borrower], key=lambda u: u["name"]
            )
            return json.dumps(
                {"users": [self._user_to_json(u) for u in result]}
            )

        raise ValueError("Unknown URL: {}".format(url))
```