The error is because in `tokenize`, the parameter `s` is `const char *`, so `p` is `const char *`, and I can't write to `*p`. I need to make a mutable copy of the string to tokenize.

I already have a `buffer` in `answer` that I use for the middle part. I can tokenize the buffer directly instead of making a copy. Let me change `tokenize` to accept a `char *` (mutable) parameter.

Let me update the code.