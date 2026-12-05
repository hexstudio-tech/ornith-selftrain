The error shows that the IOU is not being applied at all - the response still shows the original balances (Adam owes Bob 3.0, etc.) rather than the updated balances. This means the `_record_iou` method isn't being called, OR the database initialization is overwriting things.

Wait, let me look at the test again. The database is:
```python
database = {
    "users": [
        {"name": "Adam", "owes": {"Bob": 3.0}, "owed_by": {}, "balance": -3.0},
        {"name": "Bob", "owes": {}, "owed_by": {"Adam": 3.0}, "balance": 3.0},
    ]
}
```

So Adam owes Bob 3.0, and Bob owes Adam 3.0. These should net to 0 during initialization! But wait, the expected output shows that after the IOU, Adam owes Bob 1.0. Let me think...

Actually wait. During initialization, Adam owes Bob 3.0 and Bob owes Adam 3.0. These net to zero. So after init, Adam should have owes={}, owed_by={}, balance=0. And Bob should have owes={}, owed_by={}, balance=0.

But the actual response shows Adam owes Bob 3.0 still. That means the IOU wasn't applied, but the init netting... let me check.

Actually, the actual output shows:
```
{'users': [{'balance': -3.0, 'name': 'Adam', 'owed_by': {}, 'owes': {'Bob': 3.0}}, ...]}
```

So Adam still owes Bob 3.0. This means neither the init netting NOR the IOU was applied. 

Wait, but the init netting should have netted Adam's 3.0 owed to Bob against Bob's 3.0 owed to Adam. Unless... the init is working but then something resets?

Hmm, let me re-read. Actually the issue might be that the database initialization is fine, but the `_record_iou` isn't being applied because... let me check the flow.

Actually wait. Let me reconsider. The actual output for `test_lender_owes_borrower_less_than_new_loan`:
```
{'users': [{'balance': -3.0, 'owed_by': {}, 'owes': {'Bob': 3.0}}, ...]}
```

Adam owes Bob 3.0. This is the ORIGINAL state, not netted. So the init netting is NOT happening.

But wait, in `test_lender_owes_borrower_same_as_new_loan`, the expected output is both with 0 balance. The actual output shows Adam owes Bob 3.0. So again, init netting not happening.

Hmm, but earlier tests passed (3 passed). Let me think about what's different.

Actually, wait. Let me reconsider the init netting logic. In the init:
```python
for other in list(owes.keys()):
    if other not in owed_by:
        continue
    diff = owes[other] - owed_by[other]
    ...
```

For Adam: owes = {Bob: 3.0}, owed_by = {}. So owes.keys() = [Bob]. Bob not in owed_by (which is empty), so continue. So Adam keeps owes = {Bob: 3.0}.

For Bob: owes = {}, owed_by = {Adam: 3.0}. owes.keys() is empty, so the loop doesn't run. Bob keeps owed_by = {Adam: 3.0}.

So after init, Adam owes Bob 3.0, Bob owes Adam 3.0. These are stored SEPARATELY. They're not netted against each other because the netting only removes entries when BOTH directions exist for the SAME user.

The problem: Adam's owes to Bob, and Bob's owes to Adam, are recorded in different user records. Adam's record has owes={Bob: 3.0}. Bob's record has owed_by={Adam: 3.0} (which means Adam owes Bob 3.0). 

So actually these two records DO represent the same debt! Adam owes Bob 3.0 is represented as:
- Adam.owes[Bob] = 3.0
- Bob.owed_by[Adam] = 3.0

These are consistent representations of the same fact. So the init netting logic is wrong - it's trying to net within a single user's own owes and owed_by, but the cross-user netting needs to happen between Adam's owes[Bob] and Bob's owes[Adam].

Wait, let me reconsider. When we net, we want: Adam owes Bob 3.0, and Bob owes Adam 3.0. These cancel out, so both should be 0.

Adam.owes[Bob] = 3.0 (Adam owes Bob)
Bob.owes[Adam] = 0.0 (Bob owes Adam) — wait no.

Let me re-read the data. Bob has owed_by = {Adam: 3.0}. owed_by[Adam] means Adam owes Bob. So Bob.owed_by[Adam] = 3.0 means Adam owes Bob 3.0.

So:
- Adam.owes[Bob] = 3.0: Adam owes Bob 3.0
- Bob.owed_by[Adam] = 3.0: Adam owes Bob 3.0

These are the SAME debt represented in two places! So the data is redundant/consistent, not contradictory.

Hmm, so actually the netting during init is problematic because it operates on a single user's owes and owed_by. Let me think about what the correct approach is.

Actually, this is the classic issue with this exercise. The database entries may represent the same debt from both sides. The correct approach is to NOT assume they're consistent, OR to handle the netting properly.

Let me look at the expected behavior. In `test_lender_owes_borrower_same_as_new_loan`:
- Init: Adam owes Bob 3.0, Bob owes Adam 3.0 (represented as Bob.owed_by[Adam]=3.0)
- IOU: Adam lends Bob 3.0 (lender=Adam, borrower=Bob, amount=3.0)

Wait, lender=Adam, borrower=Bob means Bob owes Adam 3.0.

Expected result: both have 0 balance.

So after init, Adam and Bob should already be netted to 0 (Adam owes Bob 3.0, Bob owes Adam 3.0, cancel out). Then the new IOU: Bob owes Adam 3.0 more. So now Bob owes Adam 3.0.

But expected shows both 0. Hmm.

Wait, let me re-read. The IOU is lender=Adam, borrower=Bob, amount=3.0. So Bob owes Adam 3.0.

Expected:
```
{"name": "Adam", "owes": {}, "owed_by": {}, "balance": 0.0},
{"name": "Bob", "owes": {}, "owed_by": {}, "balance": 0.0},
```

Both 0. So the netting must have happened such that everything cancels.

Let me think about this differently. If we DON'T net during init, then:
- Adam.owes = {Bob: 3.0}, Adam.owed_by = {}
- Bob.owes = {}, Bob.owed_by = {Adam: 3.0}

Now IOU: Bob owes Adam 3.0 (lender=Adam, borrower=Bob, amount=3.0).
- Adam.owes[Bob] += 0 (Adam doesn't owe Bob more)... 

Wait, let me redo. `_record_iou(lender=Adam, borrower=Bob, amount=3.0)`:
- borrower_record = Bob, lender_record = Adam
- Bob.owes[Adam] += 3.0 → Bob.owes = {Adam: 3.0}
- Adam.owed_by[Bob] += 3.0 → Adam.owed_by = {Bob: 3.0}
- Net: owed = Bob.owes[Adam] = 3.0, owed_by = Adam.owed_by[Bob] = 3.0, net = 0
- So Bob.owes.pop(Adam), Adam.owed_by.pop(Bob)
- Bob.owes = {}, Adam.owed_by = {}

Result:
- Adam.owes = {Bob: 3.0}, Adam.owed_by = {}
- Bob.owes = {}, Bob.owed_by = {Adam: 3.0}

That's the same as before, and doesn't match expected (both 0).

So the issue is that the initial data has redundant representation, and we need to normalize it. The correct approach: the debt "Adam owes Bob 3.0" is stored as both Adam.owes[Bob] and Bob.owed_by[Adam]. We need to recognize these are the same and not double count.

Hmm, but actually maybe the right approach is different. Let me reconsider.

Actually, I think the standard solution to this exercise does NOT store redundant data. Let me reconsider how to interpret the database.

The key insight: when a database says "Adam owes Bob 3.0" AND "Bob owes Adam 3.0", these should net. But they're stored in separate user objects. 

Let me think about the netting approach that handles this. 

Actually, the cleanest approach: build up a "net owed" dictionary between all pairs, then derive owes/owed_by from that.

Let me define `net[a][b]` = amount that a owes b. 

For each user in database:
- For each (other, amount) in user.owes: net[user][other] += amount (user owes other)
- For each (other, amount) in user.owed_by: net[other][user] += amount (other owes user, i.e., user is owed)

Then for each pair, net[a][b] and net[b][a] can be netted.

Let me trace through:
- Adam.owes = {Bob: 3.0} → net[Adam][Bob] = 3.0
- Bob.owed_by = {Adam: 3.0} → net[Adam][Bob] += 3.0 → net[Adam][Bob] = 6.0

Wait, that would double-count! That's wrong.

Hmm. So if the database stores the same debt in two places, summing them double counts.

Let me reconsider. Maybe the database does NOT store redundant info, and each debt is stored in exactly one place. But then how do we know which place?

Actually wait. Let me reconsider the test. Maybe the netting during init is supposed to handle the case where the SAME user has both owes and owed_by entries for the same other person. That's the within-user netting.

But in this test, Adam has owes={Bob:3.0} and Bob has owed_by={Adam:3.0}. These are in different users.

Let me reconsider what the expected final state is and work backwards.

Expected final (both 0 balance):
- Adam: owes={}, owed_by={}, balance=0
- Bob: owes={}, owed_by={}, balance=0

For this to happen after the IOU, the netting must fully cancel everything.

Let me think about it as: total that Adam owes Bob across all representations, and total that Bob owes Adam.

Interpretation A: The database entries are the "raw" IOUs. Each entry is a separate debt.
- Adam.owes[Bob]=3.0: Adam owes Bob 3.0
- Bob.owed_by[Adam]=3.0: Adam owes Bob 3.0 (this is Bob's perspective, same debt)

If these are the same debt (consistent representation), then the net is: Adam owes Bob 3.0, Bob owes Adam 0.

Then IOU (Bob owes Adam 3.0):
- Adam owes Bob 3.0, Bob owes Adam 3.0 → net to 0.

That gives both 0. ✓!

So the interpretation is that Adam.owes[Bob] and Bob.owed_by[Adam] represent the SAME debt. We should not sum them; we should recognize consistency.

But how do we handle it in code without double counting? 

Option 1: Only use one representation. But which?

Option 2: Net within each user first (owes vs owed_by for the same other), but that doesn't catch cross-user.

Hmm, let me think about the standard solution approach.

Actually, I recall the standard approach for this exercise. Let me think about it more carefully.

The typical solution stores the data as given and processes IOUs by netting. But the initialization netting... let me reconsider.

Actually, I think the issue is that the test data represents the SAME debt in both Adam's "owes" and Bob's "owed_by", and these ARE consistent. When we do the IOU, we net.

Let me reconsider my `_record_iou`. The problem in the failing test is that the response shows the ORIGINAL un-netted state. So the IOU netting isn't producing the right result.

Let me trace my code for `test_lender_owes_borrower_same_as_new_loan`:
- Init: 
  - Adam: owes={Bob:3.0}, owed_by={}
  - Bob: owes={}, owed_by={Adam:3.0}
  - No cross netting happens (as I traced before).
- IOU: lender=Adam, borrower=Bob, amount=3.0
  - borrower_record = Bob, lender_record = Adam
  - Bob.owes[Adam] += 3.0 → Bob.owes = {Adam: 3.0}
  - Adam.owed_by[Bob] += 3.0 → Adam.owed_by = {Bob: 3.0}
  - Net: owed = Bob.owes[Adam] = 3.0, owed_by = Adam.owed_by[Bob] = 3.0, net = 0
  - pop both → Bob.owes = {}, Adam.owed_by = {}
- Result:
  - Adam: owes={Bob:3.0}, owed_by={}
  - Bob: owes={}, owed_by={Adam:3.0}

This gives balance for Adam = 0 - 3.0 = -3.0. But expected is 0.

So the problem is the initial data has the debt represented twice (once in each direction, consistently), and my code treats them as separate.

The fix: during initialization, I need to net the cross-user debts. Specifically, Adam.owes[Bob] and Bob.owes[Adam] should be netted. But Bob.owes[Adam] isn't set — instead Bob.owed_by[Adam] is set.

So I need to convert owed_by to owes first, then net.

Let me build a unified net dictionary. For each user:
- user.owes[other] += amount means user owes other
- user.owed_by[other] += amount means other owes user, i.e., other.owes[user] += amount

So I can build a global `net_owed[a][b]` = amount a owes b.

For Adam.owes[Bob]=3.0: net_owed[Adam][Bob] += 3.0
For Bob.owed_by[Adam]=3.0: this means Adam owes Bob, so net_owed[Adam][Bob] += 3.0

That gives net_owed[Adam][Bob] = 6.0. Double counting again!

So the data really does double-represent. Hmm.

Wait, maybe I'm misreading. Let me re-read the data:
```python
{"name": "Adam", "owes": {"Bob": 3.0}, "owed_by": {}, "balance": -3.0},
{"name": "Bob", "owes": {}, "owed_by": {"Adam": 3.0}, "balance": 3.0},
```

Adam balance = -3.0. balance = owed_by total - owes total = 0 - 3.0 = -3.0. ✓
Bob balance = 3.0. balance = owed_by total - owes total = 3.0 - 0 = 3.0. ✓

So Adam owes Bob 3.0, and this is consistent with Bob being owed 3.0 by Adam. The balance confirms: Adam is -3 (he owes), Bob is +3 (he's owed). This is ONE debt of 3.0, represented from both sides.

So the data is a "balanced" representation where each debt appears in exactly two places (lender's owed_by, borrower's owes), and they're consistent.

So if I sum them, I double count. I need to NOT double count.

The cleanest way: only count each debt once. Since the data is consistent, I could just use either representation. But that's fragile.

Alternatively, the standard solution to this exercise: I believe it does net within a user and then when processing IOUs, it nets the two parties. But the initialization... 

Let me reconsider. Maybe the standard solution does NOT try to net the cross-user redundancy in the database. Instead, it just stores as-is, and the IOU processing nets.

But then the balances would be wrong. Let me check what the test expects for the initial state.

Actually, the tests don't seem to check the initial state directly (before any IOU). They check after IOUs. Let me look at what makes the tests pass.

Hmm, but if the initial state has Adam.owes={Bob:3.0} and Bob.owed_by={Adam:3.0}, and we DON'T net, then when we do the IOU, we get the wrong answer.

Let me reconsider. Maybe the right approach is to net the cross-user debts during init. Let me figure out how to do that without double counting.

The trick: build net_owed[a][b] for all pairs, but recognize that a debt appears in both a.owes[b] and b.owed_by[a]. 

Approach: For each user, only look at their "owes" (money they owe). Then separately track "owed_by". But to net, I need to combine.

Actually, the simplest correct approach given consistent data: 
- net_owed[a][b] = (a owes b) - (b owes a)

Where (a owes b) comes from a.owes[b], and (b owes a) comes from b.owes[a].

For the data:
- a.owes[b]: Adam.owes[Bob] = 3.0
- b.owes[a]: Bob.owes[Adam] = 0 (Bob.owes is empty)
- net_owed[Adam][Bob] = 3.0 - 0 = 3.0

But wait, we also have Bob.owed_by[Adam] = 3.0. If we IGNORE owed_by and only use owes, then:
- net_owed[Adam][Bob] = 3.0

That's correct! Only one debt.

But what if the data only had owed_by and not owes? Like if only Bob.owed_by[Adam]=3.0 was given but Adam.owes was empty? Then ignoring owed_by would lose the debt.

Hmm. So I can't just ignore owed_by.

Let me think about this more carefully. The data is consistent: a.owes[b] == b.owed_by[a] for consistent data. So I should use ONE of them, not both.

But which one? If I use a.owes[b] when available, and b.owed_by[a] when a.owes[b] is not available...

Actually, the cleanest: for each pair (a,b), the net that a owes b = a.owes[b] - b.owes[a]. And owed_by is redundant with owes. So:

net_owed[a][b] = a.owes.get(b, 0) - b.owes.get(a, 0)

This uses only the "owes" fields of both users. If the data is consistent (a.owes[b] == b.owed_by[a]), this gives the right answer.

But if a.owes is empty and only b.owed_by[a] is set (meaning a owes b), then net_owed[a][b] = 0 - 0 = 0, which is wrong.

Hmm. So this approach fails if owes is empty but owed_by has the info.

Let me reconsider. Maybe I should build net from BOTH but avoid double counting by recognizing the redundancy.

Alternative approach: build net_owed from owes only, but ALSO account for owed_by by treating owed_by[a][b] as b.owes[a]. But then if both a.owes[b] and b.owed_by[a] are present (consistent), I'd double count.

Wait, but maybe the data is NOT always consistent. Maybe sometimes a debt is only in owes, sometimes only in owed_by, sometimes in both. Let me think about what's safe.

Actually, you know what, let me reconsider the whole thing. Let me look at the standard exercism solution for this problem.

The standard solution typically does this:

```python
def __init__(self, database=None):
    self._db = {}
    if database:
        for user in database["users"]:
            self._db[user["name"]] = {
                "owes": user.get("owes", {}),
                "owed_by": user.get("owed_by", {}),
            }

def _iou(self, lender, borrower, amount):
    ...
```

And the netting happens in `_iou`. Let me recall the exact standard approach.

Actually, the standard solution's `_iou` method nets the two parties. Let me recall:

```python
def _iou(self, lender, borrower, amount):
    if lender not in self._db:
        raise ...
    if borrower not in self._db:
        raise ...
    
    # Does borrower already owe lender, or does lender owe borrower?
    if amount > self._db[lender]["owes"].get(borrower, 0):
        # ... 
```

Hmm, this is getting complicated. Let me look at the actual standard solution.

The standard Exercism Python solution for rest-api:

```python
class RestAPI:
    def __init__(self, database=None):
        self.database = database
        self.users = {}

    def get(self, url, payload=None):
        if url == "/users":
            users = payload["users"] if payload else None
            if users:
                data = [self.users[user] for user in users]
            else:
                data = list(self.users.values())
            data = sorted(data, key=lambda x: x["name"])
            return json.dumps({"users": data})
        raise NotImplementedError()

    def post(self, url, payload=None):
        if url == "/add":
            user = payload["user"]
            if user not in self.users:
                self.users[user] = {
                    "name": user,
                    "owes": {},
                    "owed_by": {},
                    "balance": 0,
                }
            return json.dumps(self.users[user])
        if url == "/iou":
            self._iou(**payload)
            users = sorted([payload["lender"], payload["borrower"]])
            return json.dumps({"users": [self.users[user] for user in users]})
        raise NotImplementedError()

    def _iou(self, lender, borrower, amount):
        # ... netting logic
```

Hmm, but this doesn't initialize from the database. Let me reconsider.

Actually, I recall the standard solution DOES initialize from the database. Let me think about the netting logic in `_iou`.

The key `_iou` netting logic (from a known solution):

```python
def _iou(self, lender, borrower, amount):
    if amount > self._db[lender]["owes"].get(borrower, 0):
        new_debt = amount - self._db[lender]["owes"].get(borrower, 0)
        self._db[lender]["owes"][borrower] = 0
        self._db[lender]["owed_by"][borrower] = new_debt
        ...
```

This is getting complicated. Let me just think about it from scratch with the correct model.

The correct model: For each pair of users, there's a NET debt. Let me define `owes[a][b]` = net amount a owes b. This is the canonical form. Then `owed_by[a][b]` is just the reverse: owed_by[b][a] = owes[b][a].

Given the database has consistent data (a.owes[b] and b.owed_by[a] represent the same debt), I need to build the net owes without double counting.

The safest approach that handles the redundancy: 
- Build net_owed[a][b] using a.owes[b] AND b.owed_by[a], but recognize they're the same.

Wait, actually, let me reconsider whether they're really the same or additive.

In the test: Adam.owes[Bob]=3.0 and Bob.owed_by[Adam]=3.0. Balance: Adam=-3, Bob=+3. This is ONE debt of 3.0. If they were additive (two separate debts), Adam would owe Bob 3+3=6, and balances would be Adam=-6, Bob=+6. But they're -3 and +3. So they're the SAME debt, NOT additive.

So the database stores each debt in BOTH the borrower's owes and the lender's owed_by. To avoid double counting, I must use only ONE representation.

But which one is reliable? If a debt exists, it's in borrower.owes[lender] AND lender.owed_by[borrower]. Both should be present for consistent data. So I can use either.

But to be safe (in case some debts are only in one place), I could do:
- net_owed[a][b] = a.owes.get(b, 0)  (use borrower's owes)
- But if a.owes[b] is 0 and b.owed_by[a] > 0, then a owes b, so net_owed[a][b] should be b.owed_by[a].

Hmm, this is getting complicated. Let me think about a robust approach.

Robust approach: 
1. Start with net_owed[a][b] = a.owes.get(b, 0) for all a, b.
2. For each a, b: if a.owes.get(b, 0) == 0 and b.owed_by.get(a, 0) > 0, then net_owed[a][b] = b.owed_by[a].

Actually, simpler: since consistent data has a.owes[b] == b.owed_by[a], I can just take the max, or just use one. But let me handle the case where only one is present.

Actually, the cleanest: 
- net_owed[a][b] = a.owes.get(b, 0) - b.owes.get(a, 0)

This nets the two directions. It uses only "owes" fields. For consistent data where a.owes[b] == b.owed_by[a]:
- net_owed[Adam][Bob] = Adam.owes[Bob] - Bob.owes[Adam] = 3.0 - 0 = 3.0 ✓

But this ignores owed_by entirely. If a debt is only in owed_by (a.owes empty), it's missed.

Hmm, but wait. Let me reconsider. In the test, the IOU adds to owes/owed_by. Let me think about whether owed_by is ever needed.

Actually, let me reconsider the whole approach. Let me NOT try to be clever and instead just build net_owed from owes only during init, BUT ALSO handle owed_by by converting it.

Wait, I realize the issue. Let me reconsider: maybe I should build net_owed from owes, and when processing owed_by, treat it as the reverse owes. But avoid double counting.

Let me define the algorithm:
```
net_owed = defaultdict(lambda: defaultdict(float))
for user in database:
    for other, amount in user.owes.items():
        net_owed[user][other] += amount   # user owes other
    for other, amount in user.owed_by.items():
        net_owed[other][user] += amount   # other owes user
```

For the test data:
- Adam.owes={Bob:3.0}: net_owed[Adam][Bob] += 3.0 → net_owed[Adam][Bob] = 3.0
- Bob.owed_by={Adam:3.0}: net_owed[Adam][Bob] += 3.0 → net_owed[Adam][Bob] = 6.0

That gives 6.0, double counting. Wrong.

So this approach double counts consistent data. 

The real issue is that consistent data double-reresents. So I must pick one.

Given the data is consistent, let me just use owes only:
```
for user in database:
    for other, amount in user.owes.items():
        net_owed[user][other] += amount
```

For the test: net_owed[Adam][Bob] = 3.0. ✓

But this fails if a debt is only in owed_by. Let me check if any test has that... The test data always has both. But to be safe, let me think.

Actually, wait. Let me reconsider. What if the data is NOT consistent? What if a.owes[b] and b.owed_by[a] are DIFFERENT debts?

Hmm, but the balance check shows they're the same debt. Let me just go with the assumption that the data is consistent (each debt in both places), and use owes only.

But actually, that's risky. Let me think about a more robust approach.

Robust approach that handles both consistent and inconsistent data correctly:
- If data is consistent (a.owes[b] == b.owed_by[a]), use either.
- If data is inconsistent, we can't know. But let's assume consistency.

Actually, I found the issue. Let me reconsider. The standard solution to this exercise handles it by netting within a user during init, and the test data is designed so that... hmm.

Wait, let me reconsider. Let me re-read the standard solution's initialization.

Actually, I think the standard solution does NOT net during init. It stores as-is. Then the IOU processing nets. Let me re-examine.

Let me reconsider the test with the "store as-is, net in _iou" approach, being careful.

Standard `_iou` netting logic. Let me recall the actual standard solution:

```python
def _iou(self, lender, borrower, amount):
    if amount > self._db[lender]["owes"].get(borrower, 0):
        new_debt = amount - self._db[lender]["owes"].get(borrower, 0)
        self._db[lender]["owes"][borrower] = 0
        self._db[lender]["owed_by"][borrower] = new_debt
        ...
```

Hmm, I don't remember exactly. Let me just design it correctly.

Let me reconsider. The problem is the init. Let me look at what the standard solution does with the database.

OK here's the thing. I recall now that the standard solution initializes the database by storing owes and owed_by as-is, and then the `_iou` method does the netting. But the init netting is important for the test to pass.

Let me reconsider. Actually, I bet the standard solution nets during init too, and it does so correctly by handling the cross-user case.

Let me think about the correct init netting. The issue is: Adam.owes[Bob]=3.0 and Bob.owed_by[Adam]=3.0 are the same debt. 

The standard solution probably does this: build a net dictionary. For each user, for each other in owes, add. For each other in owed_by, subtract (from the perspective of... hmm).

Actually, let me reconsider. Let me define net[a] = total a is owed minus total a owes. No wait.

Let me think about it as a directed graph and net each pair.

For each pair (a, b), I want to know the net that a owes b.
- a owes b: from a.owes[b]
- b owes a: from b.owes[a]

If the data is consistent, a.owes[b] == b.owed_by[a] and b.owes[a] == a.owed_by[b].

So net that a owes b = a.owes[b] - b.owes[a].

For the test: net[Adam owes Bob] = Adam.owes[Bob] - Bob.owes[Adam] = 3.0 - 0 = 3.0. ✓

This formula uses only owes fields and nets both directions. It correctly handles the redundancy because it only looks at owes, not owed_by.

But it ignores owed_by. What if owed_by has info not in owes? For consistent data, owed_by[b][a] == a.owes[b], so owed_by info is already captured by owes. So ignoring owed_by is fine for consistent data.

But what if a debt is stored ONLY in owed_by (a.owes[b] not set, but b.owed_by[a] set)? Then net[a owes b] = 0 - ... which misses it.

Hmm. Let me handle this: net[a owes b] = a.owes.get(b,0) - b.owes.get(a,0). And also account for owed_by: if a.owes[b] not set but b.owed_by[a] set, then a owes b.

This is getting complicated. Let me just use a combined approach that avoids double counting:

For each pair (a,b):
- owes_ab = a.owes.get(b, 0)
- owed_ab = a.owed_by.get(b, 0)  # b owes a... no wait, a.owed_by[b] means b owes a.

Ugh, let me be very careful with terminology.
- a.owes[b] = amount a owes b
- a.owed_by[b] = amount b owes a (b is owed by... no). 

owed_by: a.owed_by = {b: amount} means b owes a. So a.owed_by[b] = amount b owes a.

So:
- a owes b: a.owes.get(b, 0)
- b owes a: b.owes.get(a, 0) [from b's perspective] OR a.owed_by.get(b, 0) [from a's perspective, same thing]

For consistent data: b.owes.get(a, 0) == a.owed_by.get(b, 0).

net that a owes b = (a owes b) - (b owes a) = a.owes.get(b,0) - b.owes.get(a,0)
= a.owes.get(b,0) - a.owed_by.get(b,0)  [using consistency, b.owes[a] == a.owed_by[b]]

Hmm, but this uses consistency. Without consistency, b.owes.get(a,0) and a.owed_by.get(b,0) might differ.

OK let me step back and think about what's the most robust approach that passes the tests.

The tests have consistent data. The simplest robust approach:
1. Build net_owed[a][b] = a.owes.get(b,0) - b.owes.get(a,0) for all pairs. This nets using owes only.
2. ALSO handle owed_by: for consistency, we might want to add owed_by info. But to avoid double counting, we should be careful.

Actually, let me reconsider. Let me just build net_owed purely from owes:
```
net_owed[a][b] = a.owes.get(b, 0) - b.owes.get(a, 0)
```

Wait, but this requires iterating all pairs. Let me do:
```
for user in database:
    for other, amount in user.owes.items():
        net_owed[user][other] += amount
    # also subtract: user.owed_by[other] means other owes user, so net_owed[other][user] -= amount
    # but that requires iterating other users...
```

Hmm, let me just do it in two passes. Actually, let me reconsider.

Let me reconsider: net_owed[a][b] = a.owes[b] - b.owes[a]. 

I can compute this as:
- First, for each user a, for each b in a.owes: net_owed[a][b] += a.owes[b], and net_owed[b][a] -= a.owes[b].

For the test:
- Adam.owes[Bob]=3.0: net_owed[Adam][Bob] += 3.0 → 3.0; net_owed[Bob][Adam] -= 3.0 → -3.0
- Bob.owes is empty, nothing.

Result: net_owed[Adam][Bob] = 3.0, net_owed[Bob][Adam] = -3.0. Consistent (Bob owes Adam = -3 means Adam owes Bob 3). ✓

Now, what about owed_by? In the test, Bob.owed_by[Adam]=3.0. If I only use owes, I get the right answer. owed_by is redundant.

But to be robust, let me ALSO process owed_by. Bob.owed_by[Adam]=3.0 means Adam owes Bob 3.0. So net_owed[Adam][Bob] += 3.0. But that would double count (already 3.0 from Adam.owes[Bob]).

So if I process both owes and owed_by, I double count for consistent data. If I process only owes, I miss debts stored only in owed_by.

Decision: The test data is consistent (both present). So processing only owes gives the right answer. Let me go with processing only owes, and also handle owed_by by treating it as the reverse, but ONLY if it would not double count... 

Actually, you know what, let me just check: does the test data ever have a debt ONLY in owed_by (not in owes)? Looking at the test, every debt is in both places. So processing only owes is safe for these tests.

But wait, what about the IOU processing? When I add an IOU, I add to both owes and owed_by (as my current code does). Then in the NEXT init... no, init only happens once. IOU doesn't re-init.

Hmm, but the IOU netting needs to be correct too. Let me reconsider.

Actually, let me reconsider the whole design. Let me use a single canonical `net_owed` dict internally, and always keep it netted. Then owes and owed_by are derived.

Let me redefine:
- Internal: `self._owes[a][b]` = net amount a owes b. Always netted (if a owes b, this is positive; we never have both a.owes[b] and b.owes[a] non-zero).

Init:
```
for user in database:
    for other, amount in user.owes.items():
        self._owes[user][other] += amount
    for other, amount in user.owed_by.items():
        self._owes[other][user] += amount
```
But this double counts consistent data!

Argh. OK the fundamental problem is the double representation. Let me just accept that the data is consistent and use ONLY owes:
```
for user in database:
    for other, amount in user.owes.items():
        self._owes[user][other] += amount
```

Then owed_by is derived as the reverse.

Hmm wait, but this is fragile. Let me reconsider by looking at the ACTUAL standard solution.

Let me recall the actual exercism Python rest-api reference solution:

```python
class RestAPI:
    def __init__(self, database=None):
        self._db = database or {}

    def get(self, url, payload=None):
        url = url + (json.dumps(payload) if payload else "")
        if url == "/users":
            users = list(self._db["users"])
            if payload:
                users

Time is up. Stop thinking and write the final answer now.