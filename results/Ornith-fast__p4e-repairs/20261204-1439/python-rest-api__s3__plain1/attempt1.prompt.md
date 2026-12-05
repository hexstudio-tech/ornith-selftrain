The tests failed:
```
)

rest_api.py:31: TypeError
___________ RestApiTest.test_lender_owes_borrower_less_than_new_loan ___________

self = <rest_api_test.RestApiTest testMethod=test_lender_owes_borrower_less_than_new_loan>

    def test_lender_owes_borrower_less_than_new_loan(self):
        database = {
            "users": [
                {"name": "Adam", "owes": {"Bob": 3.0}, "owed_by": {}, "balance": -3.0},
                {"name": "Bob", "owes": {}, "owed_by": {"Adam": 3.0}, "balance": 3.0},
            ]
        }
        api = RestAPI(database)
        payload = json.dumps({"lender": "Adam", "borrower": "Bob", "amount": 4.0})
>       response = api.post("/iou", payload)
                   ^^^^^^^^^^^^^^^^^^^^^^^^^

rest_api_test.py:138: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
rest_api.py:81: in post
    self._add_owe(borrower, lender, amount)
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

self = <rest_api.RestAPI object at 0x7f7ce5460f30>
a = {'name': 'Bob', 'owes': {}, 'owed_by': {'Adam': 3.0}, 'balance': 3.0}
b = {'name': 'Adam', 'owes': {'Bob': 3.0}, 'owed_by': {}, 'balance': -3.0}
amount = 4.0

    def _add_owe(self, a, b, amount):
        """Record that user 'a' owes user 'b' the given amount.
    
        Net against any existing reciprocal debt between the two users so
        that only one direction of the relationship is ever recorded.
        """
        # Update a's perspective: net (a owes b) += amount
>       net_a = a["owes"].get(b, 0.0) - a["owed_by"].get(b, 0.0) + amount
                ^^^^^^^^^^^^^^^^^^^^^
E       TypeError: cannot use 'dict' as a dict key (unhashable type: 'dict')

rest_api.py:31: TypeError
____________ RestApiTest.test_lender_owes_borrower_same_as_new_loan ____________

self = <rest_api_test.RestApiTest testMethod=test_lender_owes_borrower_same_as_new_loan>

    def test_lender_owes_borrower_same_as_new_loan(self):
        database = {
            "users": [
                {"name": "Adam", "owes": {"Bob": 3.0}, "owed_by": {}, "balance": -3.0},
                {"name": "Bob", "owes": {}, "owed_by": {"Adam": 3.0}, "balance": 3.0},
            ]
        }
        api = RestAPI(database)
        payload = json.dumps({"lender": "Adam", "borrower": "Bob", "amount": 3.0})
>       response = api.post("/iou", payload)
                   ^^^^^^^^^^^^^^^^^^^^^^^^^

rest_api_test.py:156: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
rest_api.py:81: in post
    self._add_owe(borrower, lender, amount)
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

self = <rest_api.RestAPI object at 0x7f7ce5461150>
a = {'name': 'Bob', 'owes': {}, 'owed_by': {'Adam': 3.0}, 'balance': 3.0}
b = {'name': 'Adam', 'owes': {'Bob': 3.0}, 'owed_by': {}, 'balance': -3.0}
amount = 3.0

    def _add_owe(self, a, b, amount):
        """Record that user 'a' owes user 'b' the given amount.
    
        Net against any existing reciprocal debt between the two users so
        that only one direction of the relationship is ever recorded.
        """
        # Update a's perspective: net (a owes b) += amount
>       net_a = a["owes"].get(b, 0.0) - a["owed_by"].get(b, 0.0) + amount
                ^^^^^^^^^^^^^^^^^^^^^
E       TypeError: cannot use 'dict' as a dict key (unhashable type: 'dict')

rest_api.py:31: TypeError
=========================== short test summary info ============================
FAILED rest_api_test.py::RestApiTest::test_borrower_has_negative_balance - Ty...
FAILED rest_api_test.py::RestApiTest::test_both_users_have_0_balance - TypeEr...
FAILED rest_api_test.py::RestApiTest::test_lender_has_negative_balance - Type...
FAILED rest_api_test.py::RestApiTest::test_lender_owes_borrower - TypeError: ...
FAILED rest_api_test.py::RestApiTest::test_lender_owes_borrower_less_than_new_loan
FAILED rest_api_test.py::RestApiTest::test_lender_owes_borrower_same_as_new_loan
6 failed, 3 passed in 0.03s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.