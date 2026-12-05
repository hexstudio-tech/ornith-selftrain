The problem is that the `payload` is passed as a **JSON string** (from `json.dumps`), not a dict. So `payload["lender"]` and `payload.get(...)` fail. I need to parse the payload with `json.loads` when it's a string.

rest_api.py
```python
import json


class RestAPI:
    """A minimal RESTful API for tracking IOUs between roommates.

    Internally each user is stored as::

        {"owes": {other: net_amount_owed_to_other},
         "owed_by": {other: net_amount_other_ows}}

    When an IOU is recorded the two parties' balances are netted against each
    other so that only the outstanding direction of a debt is kept.
    """

    def __init__(self, database=None):
        # name -> {"owes": {...}, "owed_by": {...}}
        self._users = {}

        if database:
            # The database may be given either as {"users": [...]} or as a
            # bare list of user entries.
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

                # Net the two directions against each other.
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

    # ------------------------------------------------------------------ #
    # Helpers
    # ------------------------------------------------------------------ #
    def _user_object(self, name):
        """Return the public representation of a single user."""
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
        """Record that ``borrower`` owes ``lender`` the given ``amount``.

        The two existing balances for this pair are netted afterwards.
        """
        borrower_record = self._users[borrower]
        lender_record = self._users[lender]

        # borrower now owes lender `amount`.
        borrower_record["owes"][lender] = (
            borrower_record["owes"].get(lender, 0.0) + amount
        )
        # lender is now owed `amount` by borrower.
        lender_record["owed_by"][borrower] = (
            lender_record["owed_by"].get(borrower, 0.0) + amount
        )

        # Net the two opposing balances between the same pair.
        owed = borrower_record["owes"].get(lender, 0.0)
        owed_by = lender_record["owed_by"].get(borrower, 0.0)
        net = owed - owed_by

        if net > 0:
            # Net positive: borrower still owes lender `net`.
            borrower_record["owes"][lender] = net
            del lender_record["owed_by"][borrower]
        elif net < 0:
            # Net negative: lender still owes borrower `-net`.
            lender_record["owed_by"][borrower] = -net
            del borrower_record["owes"][lender]
        else:
            # Balanced out completely.
            borrower_record["owes"].pop(lender, None)
            lender_record["owed_by"].pop(borrower, None)

    @staticmethod
    def _parse_payload(payload):
        """Parse a payload that may be a JSON string or an already-parsed dict."""
        if payload is None:
            return {}
        if isinstance(payload, str):
            return json.loads(payload)
        return payload

    # ------------------------------------------------------------------ #
    # HTTP surface
    # ------------------------------------------------------------------ #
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