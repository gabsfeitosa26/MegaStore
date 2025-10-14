use crate::indexer::Product;

pub struct SearchEngine {
    products: Vec<Product>,
}

impl SearchEngine {
    pub fn new(products: Vec<Product>) -> Self {
        SearchEngine { products }
    }

    pub fn search(&self, query: &str) -> Vec<&Product> {
        self.products
            .iter()
            .filter(|p| p.name.contains(query))
            .collect()
    }
}
