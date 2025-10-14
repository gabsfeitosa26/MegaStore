use megastore_search_rust::indexer::{InvertedIndex, Product};
use megastore_search_rust::search::SearchEngine;

#[test]
fn smoke_search() {
    let p = Product {
        id: "p1".to_string(),
        name: "Caneca Azul".to_string(),
        brand: "CasaBonita".to_string(),
        category: "Cozinha".to_string(),
        description: "Caneca de cerâmica azul".to_string(),
        price: 29.9,
        tags: None,
    };
    let p2 = Product {
        id: "p2".to_string(),
        name: "Caneca Vermelha".to_string(),
        brand: "CasaBonita".to_string(),
        category: "Cozinha".to_string(),
        description: "Caneca de cerâmica vermelha".to_string(),
        price: 29.9,
        tags: None,
    };
    let mut idx = InvertedIndex::new();
    idx.add_doc(p);
    idx.add_doc(p2);
    let engine = SearchEngine::new(&idx);
    let res = engine.search("caneca azul", 5);
    assert!(!res.is_empty());
    assert_eq!(res[0].0, "p1".to_string());
}
