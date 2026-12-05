The tests failed:
```
 == "/add":
            name = payload["user"]
            if name not in self._users:
                self._users[name] = {"owes": {}, "owed_by": {}}
            return json.dumps(self._user_object(name))
    
        if url == "/iou":
>           lender = payload["lender"]
                     ^^^^^^^^^^^^^^^^^
E           TypeError: string indices must be integers, not 'str'

rest_api.py:134: TypeError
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

self = <rest_api.RestAPI object at 0x7fbece4b96a0>, url = '/iou'
payload = '{"lender": "Adam", "borrower": "Bob", "amount": 4.0}'

    def post(self, url, payload=None):
        payload = payload or {}
    
        if url == "/add":
            name = payload["user"]
            if name not in self._users:
                self._users[name] = {"owes": {}, "owed_by": {}}
            return json.dumps(self._user_object(name))
    
        if url == "/iou":
>           lender = payload["lender"]
                     ^^^^^^^^^^^^^^^^^
E           TypeError: string indices must be integers, not 'str'

rest_api.py:134: TypeError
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

self = <rest_api.RestAPI object at 0x7fbece4b9d00>, url = '/iou'
payload = '{"lender": "Adam", "borrower": "Bob", "amount": 3.0}'

    def post(self, url, payload=None):
        payload = payload or {}
    
        if url == "/add":
            name = payload["user"]
            if name not in self._users:
                self._users[name] = {"owes": {}, "owed_by": {}}
            return json.dumps(self._user_object(name))
    
        if url == "/iou":
>           lender = payload["lender"]
                     ^^^^^^^^^^^^^^^^^
E           TypeError: string indices must be integers, not 'str'

rest_api.py:134: TypeError
=========================== short test summary info ============================
FAILED rest_api_test.py::RestApiTest::test_add_user - TypeError: string indic...
FAILED rest_api_test.py::RestApiTest::test_borrower_has_negative_balance - Ty...
FAILED rest_api_test.py::RestApiTest::test_both_users_have_0_balance - TypeEr...
FAILED rest_api_test.py::RestApiTest::test_get_single_user - AttributeError: ...
FAILED rest_api_test.py::RestApiTest::test_lender_has_negative_balance - Type...
FAILED rest_api_test.py::RestApiTest::test_lender_owes_borrower - TypeError: ...
FAILED rest_api_test.py::RestApiTest::test_lender_owes_borrower_less_than_new_loan
FAILED rest_api_test.py::RestApiTest::test_lender_owes_borrower_same_as_new_loan
8 failed, 1 passed in 0.03s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.