The error is on line 78: `self.pos = ...` but `self.pos` is `&mut usize`, so I need to assign with `*self.pos = ...`.

Let me fix that.