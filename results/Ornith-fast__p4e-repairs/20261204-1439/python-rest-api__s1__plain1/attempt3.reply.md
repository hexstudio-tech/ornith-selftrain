The core problem is the database stores each debt **twice** (once in the borrower's `owes`, once in the lender's `owed_by`) — e.g., "Adam owes Bob 3.0" appears as both `Adam.owes[Bob]` and `Bob.owed_by[Adam]`. My code treated these as separate debts, so they never netted.

The fix: during initialization, build a single canonical `net_owed[a][b]` (net amount *a* owes *b*) by processing `owes` and `owed_by` together, then derive the `owes`/`owed_by` dicts from it. IOUs then simply update this net dictionary.

rest_api.py
```python
import json


class RestAPI:
    """A minimal RESTful API for tracking IOUs between roommates.

    Internally the state is a single canonical mapping ``net_owed[a][b]`` giving
    the *net* amount that ``a`` owes ``b``.  Because the database records each
    debt from both sides (the borrower's ``owes`` and the lender's ``owed_by``),
    those two representations are combined during initialisation so a debt is not
    counted twice.

    A positive ``net_owed[a][b]`` means ``a`` owes ``b``; the reverse direction
    is always the negative of that, so we never keep both directions populated.
    """

    def __init__(self, database=None):
        # net_owed[a][b] = net amount that a owes b
        self._net_owed = {}

        if database:
            # The database may be given either as {"users": [...]} or as a
            # bare list of user entries.
            if isinstance(database, dict):
                entries = database.get("users", [])
            else:
                entries = database

            for entry in entries:
                name = entry["name"]
                self._ensure_user(name)

                # ``name`` owes ``other``.
                for other, amount in entry.get("owes", {}).items():
                    self._net_owed[name][other] += amount
                    self._net_owed[other][name] -= amount

                # ``other`` owes ``name`` (this is ``name``'s ``owed_by``).
                for other, amount in entry.get("owed_by", {}).items():
                    self._net_owed[other][name] += amount
                    self._net_owed[name][other] -= amount

            # Net every pair so only one direction remains populated.
            for a in list(self._net_owed.keys()):
                for b in list(self._net_owed[a].keys()):
                    if a in self._net_owed.get(b, {}) and b in self._net_owed.get(a, {}):
                        diff = self._net_owed[a][b] + self._net_owed[b][a]
                        if abs(diff) < 1e-9:
                            self._net_owed[a].pop(b, None)
                            self._net_owed[b].pop(a, None)
                        else:
                            self._net_owed[a][b] = diff
                            self._net_owed[b][a] = -diff

    # ------------------------------------------------------------------ #
    # Helpers
    # ------------------------------------------------------------------ #
    def _ensure_user(self, name):
        if name not in self._net_owed:
            self._net_owed[name] = {}

    def _user_object(self, name):
        """Return the public representation of a single user."""
        owes = {}
        owed_by = {}
        for other, amount in self._net_owed.get(name, {}).items():
            if amount > 0:
                owes[other] = amount
            elif amount < 0:
                owed_by[other] = -amount
        balance = sum(owed_by.values()) - sum(owes.values())
        return {
            "name": name,
            "owes": owes,
            "owed_by": owed_by,
            "balance": balance,
        }

    def _list_response(self, names):
        if names is None:
            names = list(self._net_owed.keys())
        ordered = sorted(names)
        return {"users": [self._user_object(name) for name in ordered]}

    def _record_iou(self, lender, borrower, amount):
        """Record that ``borrower`` owes ``lender`` the given ``amount``.

        Only the net direction between the two parties is kept.
        """
        self._ensure_user(lender)
        self._ensure_user(borrower)

        # borrower now owes lender `amount`.
        self._net_owed[borrower][lender] += amount
        self._net_owed[lender][borrower] -= amount

    # ------------------------------------------------------------------ #
    # HTTP surface
    # ------------------------------------------------------------------ #
    def get(self, url, payload=None):
        payload = self._parse_payload(payload)

        if url == "/users":
            return json.dumps(self._list_response(payload.get("users")))
        elif url.startswith("/users/"):
            name = url[len("/users/"):]
            if name in self._net_owed:
                return json.dumps(self._user_object(name))
            raise NotImplementedError("No such user: {}".format(name))
        raise NotImplementedError("Unsupported GET URL: {}".format(url))

    def post(self, url, payload=None):
        payload = self._parse_payload(payload)

        if url == "/add":
            name = payload["user"]
            self._ensure_user(name)
            return json.dumps(self._user_object(name))

        if url == "/iou":
            lender = payload["lender"]
            borrower = payload["borrower"]
            amount = payload["amount"]

            if lender not in self._net_owed or borrower not in self._net_owed:
                raise KeyError("Both lender and borrower must exist.")

            self._record_iou(lender, borrower, amount)
            return json.dumps(self._list_response([lender, borrower]))

        raise NotImplementedError("Unsupported POST URL: {}".format(url))

    @staticmethod
    def _parse_payload(payload):
        """Parse a payload that may be a JSON string or an already-parsed dict."""
        if payload is None:
            return {}
        if isinstance(payload, str):
            return json.loads(payload)
        return payload
```