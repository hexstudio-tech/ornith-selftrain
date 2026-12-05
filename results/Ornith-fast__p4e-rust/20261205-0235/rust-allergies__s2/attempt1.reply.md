# Analysis

The allergy score is a **bitmask**: each allergen maps to a bit position (eggs = bit 0, peanuts = bit 1, etc.). The `Allergen` enum variants are ordered exactly to match these bit positions (0–7), so `allergen as u32` gives the bit index, and `1 << index` gives the allergen's value.

- `is_allergic_to` → check if the corresponding bit is set via bitwise AND
- `allergies` → iterate the allergens in order and filter by `is_allergic_to`
- Higher bits (256, 512, …) are naturally ignored since we only test bits 0–7

I'll add `Clone, Copy` to the `Allergen` derive so `.cloned()` works cleanly.

src/lib.rs
```rust
pub struct Allergies {
    score: u32,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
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
        self.score & (1 << (allergen as u32)) != 0
    }

    pub fn allergies(&self) -> Vec<Allergen> {
        let all_allergens = [
            Allergen::Eggs,
            Allergen::Peanuts,
            Allergen::Shellfish,
            Allergen::Strawberries,
            Allergen::Tomatoes,
            Allergen::Chocolate,
            Allergen::Pollen,
            Allergen::Cats,
        ];

        all_allergens
            .iter()
            .filter(|&allergen| self.is_allergic_to(allergen))
            .cloned()
            .collect()
    }
}
```

Cargo.toml
```toml
[package]
name = "allergies"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```