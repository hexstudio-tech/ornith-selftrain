Looking at this problem, I need to recognize that the allergy score is essentially a bitmask, where each allergen corresponds to a power of 2. Checking if a person is allergic to an item means checking if the corresponding bit is set in the score.

Let me implement the solution:

src/lib.rs
```rust
pub struct Allergies {
    score: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Allergen {
    Eggs,
    Peanuts,
    Shellfish,
    Strawberries,
    Tomatoes,
    Chocolate,
    Pollen,
    Cats,
}

impl Allergies {
    pub fn new(score: u32) -> Self {
        Allergies { score }
    }

    pub fn is_allergic_to(&self, allergen: &Allergen) -> bool {
        let value = allergen.value();
        (self.score & value) != 0
    }

    pub fn allergies(&self) -> Vec<Allergen> {
        [
            Allergen::Eggs,
            Allergen::Peanuts,
            Allergen::Shellfish,
            Allergen::Strawberries,
            Allergen::Tomatoes,
            Allergen::Chocolate,
            Allergen::Pollen,
            Allergen::Cats,
        ]
        .into_iter()
        .filter(|allergen| self.is_allergic_to(allergen))
        .collect()
    }
}

impl Allergen {
    fn value(&self) -> u32 {
        match self {
            Allergen::Eggs => 1,
            Allergen::Peanuts => 2,
            Allergen::Shellfish => 4,
            Allergen::Strawberries => 8,
            Allergen::Tomatoes => 16,
            Allergen::Chocolate => 32,
            Allergen::Pollen => 64,
            Allergen::Cats => 128,
        }
    }
}
```

How it works:

- **`Allergies` struct** stores the raw `score` as a `u32`.
- **`new`** simply wraps the score into the struct.
- **`is_allergic_to`** looks up the allergen's bit value (via the helper `value()` method) and uses a bitwise AND (`&`) to check whether that bit is set in the score. Since values are powers of two, this correctly isolates each allergen's bit.
- **`allergies`** iterates over the known allergens in their canonical order (eggs → cats), filtering to keep only those the person is allergic to.

The requirement to **ignore** allergens scoring 256, 512, etc. is handled naturally: the `allergies` method only ever iterates over the eight known allergens (values 1–128), so higher bits in the score are never reported. And `is_allergic_to` is only ever called with a known `Allergen`, so out-of-range bits can't leak through either.