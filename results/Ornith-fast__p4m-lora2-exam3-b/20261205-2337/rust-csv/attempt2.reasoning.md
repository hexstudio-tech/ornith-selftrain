The error is that `line` is an immutable argument in `parse_field` and I'm trying to assign to it. I need to make it `mut`.

Let me fix that.