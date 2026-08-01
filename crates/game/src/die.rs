use rand::Rng;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum DieType {
    Pilot,
    Copilot,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct DieId {
    pub owner: DieType,
    pub number: u8, // 1-4
}

pub struct Die {
    value: u8,
}

impl Die {
    pub const DIE_SIDES: u8 = 6;

    pub fn new() -> Self {
        Die { value: 1 }
    }

    pub fn value(&self) -> u8 {
        self.value
    }

    pub fn roll(&mut self) -> u8 {
        self.value = rand::rng().random_range(1..=Self::DIE_SIDES);
        self.value
    }
}
