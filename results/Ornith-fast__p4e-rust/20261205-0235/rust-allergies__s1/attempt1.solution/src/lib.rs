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
