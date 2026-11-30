The error shows that `grid.split is not a function`, which means the constructor is receiving an array of strings, not a single string. I need to handle the case where `grid` is an array.

Let me update the constructor to handle both cases.