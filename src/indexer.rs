// Tornar Product público
#[derive(Debug, serde::Deserialize)]
pub struct Product {
    pub id: u32,
    pub name: String,
}

// Tornar InvertedIndex público
pub struct InvertedIndex;

impl InvertedIndex {
    pub fn new() -> Self {
        InvertedIndex
    }
}
