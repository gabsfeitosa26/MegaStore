mod indexer;
mod search;

use indexer::{Product, InvertedIndex};
use search::SearchEngine;
use anyhow::Result;
use serde_json::from_reader;
use std::fs::File;

fn main() -> Result<()> {
    let f = File::open("data/products.json")?;
    let products: Vec<Product> = from_reader(f)?;

    let engine = SearchEngine::new(products);

    println!("MegaStore Search Engine iniciado!");

    let query = "Laptop";
    let results = engine.search(query);
    println!("Resultados para '{}': {:?}", query, results);

    Ok(())
}
