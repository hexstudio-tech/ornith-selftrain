The error is because `strdup` is a POSIX function that isn't declared in strict C99/C11 mode without the right feature test macro. I need to either define `_POSIX_C_SOURCE` or implement my own string duplication.

The simplest fix is to not use `strdup` and instead implement the string copying myself, or define the feature test macro at the top of the file.

Let me just avoid `strdup` entirely and implement a manual copy using `strlen` and `malloc`. That way it's portable and doesn't depend on feature test macros.

Let me rewrite the code without `strdup`.