The linker error is `undefined reference to answer`. This means the `wordy.c` file isn't being compiled/linked. Let me check the makefile to understand what files it expects.

The error shows it's compiling `test_wordy.c` but can't find `answer`. The issue is likely that the Makefile isn't compiling `wordy.c`. Let me look at the Makefile.

Let me check the makefile to understand what's expected.