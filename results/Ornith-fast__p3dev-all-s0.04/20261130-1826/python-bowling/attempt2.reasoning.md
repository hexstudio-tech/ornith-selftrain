The issue is that my `roll` method tries to access `rolls[i]` before the roll is appended, causing an IndexError when the frame starts empty. I need to append the roll first, then validate.

Let me rewrite the `roll` method properly.