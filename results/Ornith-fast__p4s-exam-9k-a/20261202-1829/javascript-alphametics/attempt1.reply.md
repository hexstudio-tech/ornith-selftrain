# Algemene analyse

Ik moet een alphametics-oplosser implementeren die:
1. De puzzel parseert (de woorden links en het resultaat rechts)
2. Alle unieke letters identificeert
3. Eerste letters van meercifferige getallen markeert (die niet nul mogen zijn)
4. Alle mogelijke cijfer-toewijzingen uitprobeert totdat een geldige som gevonden is

# Oplossing

alphametics.js
```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  // Extract all words (sequences of letters)
  const words = puzzle.match(/[A-Z]+/g);
  if (!words) {
    throw new Error('Invalid puzzle');
  }

  // Everything except the last word is an addend; the last word is the result
  const addends = words.slice(0, -1);
  const result = words[words.length - 1];
  const allWords = [...addends, result];

  // Collect all unique letters
  const letters = new Set();
  for (const word of allWords) {
    for (const char of word) {
      letters.add(char);
    }
  }
  const uniqueLetters = [...letters];

  // Leading letters of multi-digit numbers cannot be zero
  const leadingLetters = new Set();
  for (const word of allWords) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  const assignment = {};
  const usedDigits = new Set();

  const wordToNumber = (word) => {
    let num = 0;
    for (const char of word) {
      num = num * 10 + assignment[char];
    }
    return num;
  };

  const isValid = () => {
    let sum = 0;
    for (const word of addends) {
      sum += wordToNumber(word);
    }
    return sum === wordToNumber(result);
  };

  const backtrack = (index) => {
    if (index === uniqueLetters.length) {
      return isValid();
    }

    const letter = uniqueLetters[index];
    for (let digit = 0; digit <= 9; digit++) {
      if (usedDigits.has(digit)) continue;
      if (digit === 0 && leadingLetters.has(letter)) continue;

      assignment[letter] = digit;
      usedDigits.add(digit);

      if (backtrack(index + 1)) return true;

      usedDigits.delete(digit);
    }

    return false;
  };

  if (backtrack(0)) {
    return assignment;
  }

  throw new Error('No solution');
};
```

# Toelichting

- **Parsing**: `puzzle.match(/[A-Z]+/g)` extrahert alle woorden. Het laatste woord is het resultaat, de rest zijn de getallen die opgeteld worden.
- **Unieke letters**: Ik verzamel alle letters in een `Set` zodat elke letter precies één keer een cijfer krijgt.
- **Eerste letters**: Woorden met meer dan één cijfer mogen niet met een nul beginnen.
- **Backtracking**: Ik wijs systematisch cijfer aan cijfer toe (met `usedDigits` om dubbele cijfers te voorkomen) en valideren tot slot of de som klopt. Zodra een geldige toewijzing gevonden is, wordt deze teruggegeven als object (bijv. `{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }`).

Voor `SEND + MORE = MONEY` levert dit de juiste oplossing `9567 + 1085 = 10652` op.