The tests expect the result format to use arrays `[line, column]` instead of objects `{ line, column }`. Also, for words that don't exist, the value should be `undefined` instead of `null`.

Let me update the code accordingly.

For the location, I'll use `[line, column]` format. For missing words, return `undefined`.