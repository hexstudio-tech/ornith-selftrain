Looking at this task, I need to implement a bitmask-based allergen detection system. Each allergen corresponds to a bit position (eggs=bit 0, peanuts=bit 1, etc.), so I can use bitwise AND to check for allergies.

The `Allergen` enum variants are already in the correct order matching their bit positions, so I can use enum integer casts to map between them.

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
        let index = *allergen as u32;
        (self.score & (1u32 << index)) != 0
    }

    pub fn allergies(&self) -> Vec<Allergen> {
        (0..8)
            .filter(|&i| (self.score & (1u32 << i)) != 0)
            .map(|i| i as Allergen)
            .collect()
    }
}
```

**How it works:**

- **`new`** stores the raw score.
- **`is_allergic_to`** converts the allergen to its bit index via the enum's discriminant (`Eggs`→0, `Peanuts`→1, … `Cats`→7), then does a bitwise AND with `1 << index`. If the result is non-zero, the person is allergic.
- **`allergies`** iterates over the 8 known allergens in order, keeping only those whose bit is set in the score. This naturally ignores higher bits (256, 512, …) since we only check `0..8`, satisfying the note about unlisted allergens.

For example, a score of `34` = `0b100010`, which sets bit 1 (peanuts) and bit 5 (chocolate), correctly producing `[Peanuts, Chocolate]`.