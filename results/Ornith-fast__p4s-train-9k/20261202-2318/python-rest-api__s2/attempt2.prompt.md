The tests failed:
```
than_new_loan ___________

self = <rest_api_test.RestApiTest testMethod=test_lender_owes_borrower_less_than_new_loan>

    def test_lender_owes_borrower_less_than_new_loan(self):
        database = {
            "users": [
                {"name": "Adam", "owes": {"Bob": 3.0}, "owed_by": {}, "balance": -3.0},
                {"name": "Bob", "owes": {}, "owed_by": {"Adam": 3.0}, "balance": 3.0},
            ]
        }
>       api = RestAPI(database)
              ^^^^^^^^^^^^^^^^^

rest_api_test.py:136: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

self = <rest_api.RestAPI object at 0x7f1b06551370>
database = {'users': [{'name': 'Adam', 'owes': {'Bob': 3.0}, 'owed_by': {}, 'balance': -3.0}, {'name': 'Bob', 'owes': {}, 'owed_by': {'Adam': 3.0}, 'balance': 3.0}]}

    def __init__(self, database=None):
        if database is None:
            database = []
        # Keep a working copy of the database
>       self._database = [dict(user) for user in database]
                          ^^^^^^^^^^
E       ValueError: dictionary update sequence element #0 has length 1; 2 is required

rest_api.py:9: ValueError
____________ RestApiTest.test_lender_owes_borrower_same_as_new_loan ____________

self = <rest_api_test.RestApiTest testMethod=test_lender_owes_borrower_same_as_new_loan>

    def test_lender_owes_borrower_same_as_new_loan(self):
        database = {
            "users": [
                {"name": "Adam", "owes": {"Bob": 3.0}, "owed_by": {}, "balance": -3.0},
                {"name": "Bob", "owes": {}, "owed_by": {"Adam": 3.0}, "balance": 3.0},
            ]
        }
>       api = RestAPI(database)
              ^^^^^^^^^^^^^^^^^

rest_api_test.py:154: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

self = <rest_api.RestAPI object at 0x7f1b065518c0>
database = {'users': [{'name': 'Adam', 'owes': {'Bob': 3.0}, 'owed_by': {}, 'balance': -3.0}, {'name': 'Bob', 'owes': {}, 'owed_by': {'Adam': 3.0}, 'balance': 3.0}]}

    def __init__(self, database=None):
        if database is None:
            database = []
        # Keep a working copy of the database
>       self._database = [dict(user) for user in database]
                          ^^^^^^^^^^
E       ValueError: dictionary update sequence element #0 has length 1; 2 is required

rest_api.py:9: ValueError
__________________________ RestApiTest.test_no_users ___________________________

self = <rest_api_test.RestApiTest testMethod=test_no_users>

    def test_no_users(self):
        database = {"users": []}
>       api = RestAPI(database)
              ^^^^^^^^^^^^^^^^^

rest_api_test.py:16: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

self = <rest_api.RestAPI object at 0x7f1b065be750>, database = {'users': []}

    def __init__(self, database=None):
        if database is None:
            database = []
        # Keep a working copy of the database
>       self._database = [dict(user) for user in database]
                          ^^^^^^^^^^
E       ValueError: dictionary update sequence element #0 has length 1; 2 is required

rest_api.py:9: ValueError
=========================== short test summary info ============================
FAILED rest_api_test.py::RestApiTest::test_add_user - ValueError: dictionary ...
FAILED rest_api_test.py::RestApiTest::test_borrower_has_negative_balance - Va...
FAILED rest_api_test.py::RestApiTest::test_both_users_have_0_balance - ValueE...
FAILED rest_api_test.py::RestApiTest::test_get_single_user - ValueError: dict...
FAILED rest_api_test.py::RestApiTest::test_lender_has_negative_balance - Valu...
FAILED rest_api_test.py::RestApiTest::test_lender_owes_borrower - ValueError:...
FAILED rest_api_test.py::RestApiTest::test_lender_owes_borrower_less_than_new_loan
FAILED rest_api_test.py::RestApiTest::test_lender_owes_borrower_same_as_new_loan
FAILED rest_api_test.py::RestApiTest::test_no_users - ValueError: dictionary ...
9 failed in 0.03s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.