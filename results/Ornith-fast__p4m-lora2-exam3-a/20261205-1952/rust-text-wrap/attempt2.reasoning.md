The lifetime error is due to the closure `flush` having two different lifetimes for the input and output references. Let me rewrite the code to avoid this issue. I'll simplify by not using a closure, and instead handle the flush logic inline.

Let me rewrite the `wrap` function to avoid the closure lifetime issue.