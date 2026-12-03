The error is clear: `rev(self)` needs to be `rev(mut self)` because it calls `self.pop()` which requires `&mut self`.

Let me fix that.