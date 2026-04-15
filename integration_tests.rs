// ============================================================
// Testes de Integração - Sistema de Busca MegaStore
// Autor: Guilherme Oliveira Silva Santos
// RA: 143422
// ============================================================

use megastore_lib::{populate_demo_catalog, Product, SearchEngine};

fn setup_engine() -> SearchEngine {
    let mut engine = SearchEngine::new();
    populate_demo_catalog(&mut engine);
    engine
}

// ---------- Testes de indexação ----------

#[test]
fn test_catalog_loads_correct_count() {
    let engine = setup_engine();
    assert_eq!(engine.total_products(), 8, "Deve ter 8 produtos no catálogo demo");
}

#[test]
fn test_add_single_product() {
    let mut engine = SearchEngine::new();
    let p = Product::new(99, "Monitor Ultra", "AOC", "Eletrônicos", 1200.0, "Monitor 4K", vec!["monitor"]);
    engine.add_product(p);
    assert_eq!(engine.total_products(), 1);
}

// ---------- Testes de busca por nome ----------

#[test]
fn test_search_by_name_full_match() {
    let engine = setup_engine();
    let results = engine.search_by_name("smartphone samsung galaxy s24");
    assert!(!results.is_empty(), "Deve encontrar pelo nome completo");
    assert_eq!(results[0].id, 1);
}

#[test]
fn test_search_by_name_partial_token() {
    let engine = setup_engine();
    let results = engine.search_by_name("samsung");
    assert!(!results.is_empty(), "Deve encontrar pelo token 'samsung'");
}

#[test]
fn test_search_by_name_case_insensitive() {
    let engine = setup_engine();
    let results_lower = engine.search_by_name("samsung");
    let results_upper = engine.search_by_name("SAMSUNG");
    assert_eq!(
        results_lower.len(),
        results_upper.len(),
        "Busca deve ser case-insensitive"
    );
}

#[test]
fn test_search_by_name_not_found() {
    let engine = setup_engine();
    let results = engine.search_by_name("produto inexistente xyz123");
    assert!(results.is_empty(), "Deve retornar vazio para produto inexistente");
}

// ---------- Testes de busca por marca ----------

#[test]
fn test_search_by_brand_found() {
    let engine = setup_engine();
    let results = engine.search_by_brand("sony");
    assert!(!results.is_empty());
    assert!(results.iter().all(|p| p.brand.to_lowercase() == "sony"));
}

#[test]
fn test_search_by_brand_not_found() {
    let engine = setup_engine();
    let results = engine.search_by_brand("MarcaFalsa");
    assert!(results.is_empty());
}

// ---------- Testes de busca por categoria ----------

#[test]
fn test_search_by_category_electronics() {
    let engine = setup_engine();
    let results = engine.search_by_category("eletrônicos");
    assert!(results.len() >= 4, "Deve ter pelo menos 4 eletrônicos");
}

#[test]
fn test_search_by_category_vestuario() {
    let engine = setup_engine();
    let results = engine.search_by_category("vestuário");
    assert!(!results.is_empty());
}

// ---------- Testes de busca por tag ----------

#[test]
fn test_search_by_tag_found() {
    let engine = setup_engine();
    let results = engine.search_by_tag("bluetooth");
    assert!(!results.is_empty());
}

#[test]
fn test_search_by_tag_not_found() {
    let engine = setup_engine();
    let results = engine.search_by_tag("tagquenonexiste");
    assert!(results.is_empty());
}

// ---------- Testes de busca geral ----------

#[test]
fn test_search_all_returns_relevant_results() {
    let engine = setup_engine();
    let results = engine.search_all("samsung");
    assert!(!results.is_empty());
}

#[test]
fn test_search_all_no_duplicates() {
    let engine = setup_engine();
    let results = engine.search_all("eletrônicos");
    let ids: Vec<u64> = results.iter().map(|p| p.id).collect();
    let mut unique_ids = ids.clone();
    unique_ids.dedup();
    assert_eq!(ids.len(), unique_ids.len(), "Não deve haver produtos duplicados");
}

// ---------- Testes de busca por preço ----------

#[test]
fn test_search_by_price_range_valid() {
    let engine = setup_engine();
    let results = engine.search_by_price_range(500.0, 2000.0);
    assert!(!results.is_empty());
    for p in &results {
        assert!(p.price >= 500.0 && p.price <= 2000.0);
    }
}

#[test]
fn test_search_by_price_range_empty() {
    let engine = setup_engine();
    let results = engine.search_by_price_range(0.01, 0.99);
    assert!(results.is_empty(), "Não deve ter produtos abaixo de R$1");
}

// ---------- Testes de busca por ID ----------

#[test]
fn test_get_by_id_found() {
    let engine = setup_engine();
    let product = engine.get_by_id(1);
    assert!(product.is_some());
    assert_eq!(product.unwrap().id, 1);
}

#[test]
fn test_get_by_id_not_found() {
    let engine = setup_engine();
    let product = engine.get_by_id(9999);
    assert!(product.is_none());
}

// ---------- Testes de remoção ----------

#[test]
fn test_remove_product() {
    let mut engine = setup_engine();
    let before = engine.total_products();
    let removed = engine.remove_product(1);
    assert!(removed.is_some());
    assert_eq!(engine.total_products(), before - 1);
    assert!(engine.get_by_id(1).is_none());
}

#[test]
fn test_remove_product_updates_index() {
    let mut engine = setup_engine();
    engine.remove_product(1);
    let results = engine.search_by_brand("samsung");
    assert!(results.iter().all(|p| p.id != 1));
}

#[test]
fn test_remove_nonexistent_product() {
    let mut engine = setup_engine();
    let result = engine.remove_product(9999);
    assert!(result.is_none());
}
