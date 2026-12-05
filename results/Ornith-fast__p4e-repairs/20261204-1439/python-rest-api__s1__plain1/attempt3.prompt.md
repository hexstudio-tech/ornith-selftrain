The tests failed:
```
er_owes_borrower_less_than_new_loan>

    def test_lender_owes_borrower_less_than_new_loan(self):
        database = {
            "users": [
                {"name": "Adam", "owes": {"Bob": 3.0}, "owed_by": {}, "balance": -3.0},
                {"name": "Bob", "owes": {}, "owed_by": {"Adam": 3.0}, "balance": 3.0},
            ]
        }
        api = RestAPI(database)
        payload = json.dumps({"lender": "Adam", "borrower": "Bob", "amount": 4.0})
        response = api.post("/iou", payload)
        expected = {
            "users": [
                {"name": "Adam", "owes": {}, "owed_by": {"Bob": 1.0}, "balance": 1.0},
                {"name": "Bob", "owes": {"Adam": 1.0}, "owed_by": {}, "balance": -1.0},
            ]
        }
>       self.assertDictEqual(json.loads(response), expected)
E       AssertionError: {'use[27 chars]s': {'Bob': 3.0}, 'owed_by': {}, 'balance': -3[71 chars].0}]} != {'use[27 chars]s': {}, 'owed_by': {'Bob': 1.0}, 'balance': 1.[71 chars].0}]}
E       - {'users': [{'balance': -3.0,
E       ?                        ^^
E       
E       + {'users': [{'balance': 1.0,
E       ?                        ^
E       
E                     'name': 'Adam',
E       +             'owed_by': {'Bob': 1.0},
E       +             'owes': {}},
E       +            {'balance': -1.0,
E       +             'name': 'Bob',
E                     'owed_by': {},
E       -             'owes': {'Bob': 3.0}},
E       -            {'balance': 3.0,
E       -             'name': 'Bob',
E       -             'owed_by': {'Adam': 3.0},
E       ?                 ^^^^            ^   ^
E       
E       +             'owes': {'Adam': 1.0}}]}
E       ?                 ^            ^   ^^^
E       
E       -             'owes': {}}]}

rest_api_test.py:145: AssertionError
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
        response = api.post("/iou", payload)
        expected = {
            "users": [
                {"name": "Adam", "owes": {}, "owed_by": {}, "balance": 0.0},
                {"name": "Bob", "owes": {}, "owed_by": {}, "balance": 0.0},
            ]
        }
>       self.assertDictEqual(json.loads(response), expected)
E       AssertionError: {'use[27 chars]s': {'Bob': 3.0}, 'owed_by': {}, 'balance': -3[71 chars].0}]} != {'use[27 chars]s': {}, 'owed_by': {}, 'balance': 0.0}, {'name[49 chars].0}]}
E       + {'users': [{'balance': 0.0, 'name': 'Adam', 'owed_by': {}, 'owes': {}},
E       +            {'balance': 0.0, 'name': 'Bob', 'owed_by': {}, 'owes': {}}]}
E       - {'users': [{'balance': -3.0,
E       -             'name': 'Adam',
E       -             'owed_by': {},
E       -             'owes': {'Bob': 3.0}},
E       -            {'balance': 3.0,
E       -             'name': 'Bob',
E       -             'owed_by': {'Adam': 3.0},
E       -             'owes': {}}]}

rest_api_test.py:163: AssertionError
=========================== short test summary info ============================
FAILED rest_api_test.py::RestApiTest::test_borrower_has_negative_balance - As...
FAILED rest_api_test.py::RestApiTest::test_both_users_have_0_balance - Assert...
FAILED rest_api_test.py::RestApiTest::test_lender_has_negative_balance - Asse...
FAILED rest_api_test.py::RestApiTest::test_lender_owes_borrower - AssertionEr...
FAILED rest_api_test.py::RestApiTest::test_lender_owes_borrower_less_than_new_loan
FAILED rest_api_test.py::RestApiTest::test_lender_owes_borrower_same_as_new_loan
6 failed, 3 passed in 0.02s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.