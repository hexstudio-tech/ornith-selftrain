The tests are failing because they're still hitting the `todo!()` at line 39. That's very strange — my code should have replaced it. Let me look at the error again.

The panic says: `not yet implemented: Convert [1, 0, 1] from base 2 to base 10` at `src/lib.rs:39:5`.

This means the tests are running against the OLD code (the `todo!()` version), not my new code. The file must not have been updated, or the tests are cached.

Wait, but the instructions say to reply with the complete new content. The issue is that my code wasn't actually applied to the file. Let me re-provide the complete file content.

Actually, looking more carefully — the panic is at line 39 which is the `todo!()`. My implementation doesn't have a `todo!()` anymore. So the file still contains the original. I need to provide the complete new content again.

Let me just provide the complete file with my implementation.