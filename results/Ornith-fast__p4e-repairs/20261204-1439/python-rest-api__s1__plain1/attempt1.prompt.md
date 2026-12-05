The tests failed:
```

rest_api.py:120: TypeError
__________________________ RestApiTest.test_no_users ___________________________

self = <rest_api_test.RestApiTest testMethod=test_no_users>

    def test_no_users(self):
        database = {"users": []}
        api = RestAPI(database)
    
        response = api.get("/users")
        expected = {"users": []}
>       self.assertDictEqual(json.loads(response), expected)
                             ^^^^^^^^^^^^^^^^^^^^

rest_api_test.py:20: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

s = {'users': []}, cls = None, object_hook = None, parse_float = None
parse_int = None, parse_constant = None, object_pairs_hook = None, kw = {}

    def loads(s, *, cls=None, object_hook=None, parse_float=None,
            parse_int=None, parse_constant=None, object_pairs_hook=None, **kw):
        """Deserialize ``s`` (a ``str``, ``bytes`` or ``bytearray`` instance
        containing a JSON document) to a Python object.
    
        ``object_hook`` is an optional function that will be called with the
        result of any object literal decode (a ``dict``). The return value of
        ``object_hook`` will be used instead of the ``dict``. This feature
        can be used to implement custom decoders (e.g. JSON-RPC class hinting).
    
        ``object_pairs_hook`` is an optional function that will be called with
        the result of any object literal decoded with an ordered list of pairs.
        The return value of ``object_pairs_hook`` will be used instead of the
        ``dict``.  This feature can be used to implement custom decoders.  If
        ``object_hook`` is also defined, the ``object_pairs_hook`` takes
        priority.
    
        ``parse_float``, if specified, will be called with the string
        of every JSON float to be decoded. By default this is equivalent to
        float(num_str). This can be used to use another datatype or parser
        for JSON floats (e.g. decimal.Decimal).
    
        ``parse_int``, if specified, will be called with the string
        of every JSON int to be decoded. By default this is equivalent to
        int(num_str). This can be used to use another datatype or parser
        for JSON integers (e.g. float).
    
        ``parse_constant``, if specified, will be called with one of the
        following strings: -Infinity, Infinity, NaN.
        This can be used to raise an exception if invalid JSON numbers
        are encountered.
    
        To use a custom ``JSONDecoder`` subclass, specify it with the ``cls``
        kwarg; otherwise ``JSONDecoder`` is used.
        """
        if isinstance(s, str):
            if s.startswith('\ufeff'):
                raise JSONDecodeError("Unexpected UTF-8 BOM (decode using utf-8-sig)",
                                      s, 0)
        else:
            if not isinstance(s, (bytes, bytearray)):
>               raise TypeError(f'the JSON object must be str, bytes or bytearray, '
                                f'not {s.__class__.__name__}')
E               TypeError: the JSON object must be str, bytes or bytearray, not dict

/usr/lib64/python3.14/json/__init__.py:345: TypeError
=========================== short test summary info ============================
FAILED rest_api_test.py::RestApiTest::test_add_user - TypeError: string indic...
FAILED rest_api_test.py::RestApiTest::test_borrower_has_negative_balance - Ty...
FAILED rest_api_test.py::RestApiTest::test_both_users_have_0_balance - TypeEr...
FAILED rest_api_test.py::RestApiTest::test_get_single_user - AttributeError: ...
FAILED rest_api_test.py::RestApiTest::test_lender_has_negative_balance - Type...
FAILED rest_api_test.py::RestApiTest::test_lender_owes_borrower - TypeError: ...
FAILED rest_api_test.py::RestApiTest::test_lender_owes_borrower_less_than_new_loan
FAILED rest_api_test.py::RestApiTest::test_lender_owes_borrower_same_as_new_loan
FAILED rest_api_test.py::RestApiTest::test_no_users - TypeError: the JSON obj...
9 failed in 0.04s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.