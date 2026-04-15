// ============================================================
// Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore
// Autor: Guilherme Oliveira Silva Santos
// RA: 143422
// Disciplina: Data Structures Strategy and Implementation
// ============================================================

use std::collections::HashMap;

/// Representa um produto no catálogo da MegaStore.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub brand: String,
    pub category: String,
    pub price: f64,
    pub description: String,
    pub tags: Vec<String>,
}

impl Product {
    pub fn new(
        id: u64,
        name: &str,
        brand: &str,
        category: &str,
        price: f64,
        description: &str,
        tags: Vec<&str>,
    ) -> Self {
        Product {
            id,
            name: name.to_string(),
            brand: brand.to_string(),
            category: category.to_string(),
            price,
            description: description.to_string(),
            tags: tags.iter().map(|t| t.to_string()).collect(),
        }
    }
}

/// Índice invertido: mapeia termo -> conjunto de IDs de produtos.
/// Utiliza HashMap para busca em O(1) médio.
pub type InvertedIndex = HashMap<String, Vec<u64>>;

/// Catálogo principal indexado por ID do produto.
pub type ProductCatalog = HashMap<u64, Product>;

/// Motor de busca da MegaStore utilizando tabelas hash e índice invertido.
pub struct SearchEngine {
    catalog: ProductCatalog,
    index_by_name: InvertedIndex,
    index_by_brand: InvertedIndex,
    index_by_category: InvertedIndex,
    index_by_tag: InvertedIndex,
}

impl SearchEngine {
    /// Cria um novo motor de busca vazio.
    pub fn new() -> Self {
        SearchEngine {
            catalog: HashMap::new(),
            index_by_name: HashMap::new(),
            index_by_brand: HashMap::new(),
            index_by_category: HashMap::new(),
            index_by_tag: HashMap::new(),
        }
    }

    /// Normaliza uma string para busca (minúsculas, sem espaços extras).
    fn normalize(s: &str) -> String {
        s.trim().to_lowercase()
    }

    /// Indexa os tokens de um texto no índice especificado.
    fn index_tokens(index: &mut InvertedIndex, text: &str, product_id: u64) {
        let normalized = Self::normalize(text);
        // Indexa o texto completo
        index
            .entry(normalized.clone())
            .or_default()
            .push(product_id);

        // Indexa cada token (palavra) individualmente
        for token in normalized.split_whitespace() {
            index
                .entry(token.to_string())
                .or_default()
                .push(product_id);
        }
    }

    /// Adiciona um produto ao catálogo e atualiza todos os índices.
    /// Complexidade: O(k) onde k é o número de tokens do produto.
    pub fn add_product(&mut self, product: Product) {
        let id = product.id;

        Self::index_tokens(&mut self.index_by_name, &product.name.clone(), id);
        Self::index_tokens(&mut self.index_by_brand, &product.brand.clone(), id);
        Self::index_tokens(&mut self.index_by_category, &product.category.clone(), id);

        for tag in &product.tags.clone() {
            Self::index_tokens(&mut self.index_by_tag, tag, id);
        }

        self.catalog.insert(id, product);
    }

    /// Busca produtos por nome (parcial ou completo).
    /// Complexidade média: O(1) para lookup no índice + O(m) para recuperar resultados.
    pub fn search_by_name(&self, query: &str) -> Vec<&Product> {
        self.lookup_index(&self.index_by_name, query)
    }

    /// Busca produtos por marca.
    pub fn search_by_brand(&self, query: &str) -> Vec<&Product> {
        self.lookup_index(&self.index_by_brand, query)
    }

    /// Busca produtos por categoria.
    pub fn search_by_category(&self, query: &str) -> Vec<&Product> {
        self.lookup_index(&self.index_by_category, query)
    }

    /// Busca produtos por tag.
    pub fn search_by_tag(&self, query: &str) -> Vec<&Product> {
        self.lookup_index(&self.index_by_tag, query)
    }

    /// Busca em múltiplos campos simultaneamente (nome, marca, categoria, tag).
    /// Retorna resultados únicos, ordenados por relevância (mais campos = mais relevante).
    pub fn search_all(&self, query: &str) -> Vec<&Product> {
        let mut score_map: HashMap<u64, usize> = HashMap::new();

        let sources = [
            self.lookup_ids(&self.index_by_name, query),
            self.lookup_ids(&self.index_by_brand, query),
            self.lookup_ids(&self.index_by_category, query),
            self.lookup_ids(&self.index_by_tag, query),
        ];

        for ids in &sources {
            for &id in ids {
                *score_map.entry(id).or_insert(0) += 1;
            }
        }

        let mut scored: Vec<(u64, usize)> = score_map.into_iter().collect();
        scored.sort_by(|a, b| b.1.cmp(&a.1));

        scored
            .iter()
            .filter_map(|(id, _)| self.catalog.get(id))
            .collect()
    }

    /// Busca por faixa de preço.
    pub fn search_by_price_range(&self, min: f64, max: f64) -> Vec<&Product> {
        self.catalog
            .values()
            .filter(|p| p.price >= min && p.price <= max)
            .collect()
    }

    /// Recupera um produto pelo ID em O(1).
    pub fn get_by_id(&self, id: u64) -> Option<&Product> {
        self.catalog.get(&id)
    }

    /// Remove um produto do catálogo e de todos os índices.
    pub fn remove_product(&mut self, id: u64) -> Option<Product> {
        if let Some(product) = self.catalog.remove(&id) {
            Self::remove_from_index(&mut self.index_by_name, &product.name, id);
            Self::remove_from_index(&mut self.index_by_brand, &product.brand, id);
            Self::remove_from_index(&mut self.index_by_category, &product.category, id);
            for tag in &product.tags {
                Self::remove_from_index(&mut self.index_by_tag, tag, id);
            }
            Some(product)
        } else {
            None
        }
    }

    /// Retorna o total de produtos indexados.
    pub fn total_products(&self) -> usize {
        self.catalog.len()
    }

    // ---- helpers privados ----

    fn lookup_ids(&self, index: &InvertedIndex, query: &str) -> Vec<u64> {
        let key = Self::normalize(query);
        index.get(&key).cloned().unwrap_or_default()
    }

    fn lookup_index<'a>(&'a self, index: &InvertedIndex, query: &str) -> Vec<&'a Product> {
        let ids = self.lookup_ids(index, query);
        ids.iter()
            .filter_map(|id| self.catalog.get(id))
            .collect()
    }

    fn remove_from_index(index: &mut InvertedIndex, text: &str, product_id: u64) {
        let normalized = Self::normalize(text);
        let keys: Vec<String> = std::iter::once(normalized.clone())
            .chain(normalized.split_whitespace().map(|s| s.to_string()))
            .collect();

        for key in keys {
            if let Some(ids) = index.get_mut(&key) {
                ids.retain(|&id| id != product_id);
            }
        }
    }
}

impl Default for SearchEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Popula o motor de busca com produtos de demonstração.
pub fn populate_demo_catalog(engine: &mut SearchEngine) {
    let products = vec![
        Product::new(
            1,
            "Smartphone Samsung Galaxy S24",
            "Samsung",
            "Eletrônicos",
            4_999.99,
            "Smartphone flagship com tela AMOLED 6.2 polegadas e câmera de 50MP.",
            vec!["smartphone", "android", "celular", "5g"],
        ),
        Product::new(
            2,
            "Notebook Dell Inspiron 15",
            "Dell",
            "Eletrônicos",
            3_299.90,
            "Notebook com processador Intel Core i7, 16GB RAM e SSD 512GB.",
            vec!["notebook", "laptop", "computador", "intel"],
        ),
        Product::new(
            3,
            "Tênis Nike Air Max 270",
            "Nike",
            "Vestuário",
            799.99,
            "Tênis esportivo com amortecimento Air Max para corrida e uso casual.",
            vec!["tenis", "esporte", "corrida", "nike"],
        ),
        Product::new(
            4,
            "Cafeteira Nespresso Vertuo",
            "Nespresso",
            "Eletrodomésticos",
            599.00,
            "Cafeteira de cápsulas com tecnologia Centrifusion para café perfeito.",
            vec!["cafe", "cafeteira", "capsulas", "cozinha"],
        ),
        Product::new(
            5,
            "Smart TV LG OLED 55 4K",
            "LG",
            "Eletrônicos",
            6_499.00,
            "Televisão OLED 55 polegadas com resolução 4K e sistema webOS.",
            vec!["tv", "televisao", "oled", "4k", "smart"],
        ),
        Product::new(
            6,
            "Mochila Samsonite Pro-DLX",
            "Samsonite",
            "Acessórios",
            489.90,
            "Mochila executiva com compartimento para notebook e porta USB.",
            vec!["mochila", "bolsa", "viagem", "notebook"],
        ),
        Product::new(
            7,
            "Fone de Ouvido Sony WH-1000XM5",
            "Sony",
            "Eletrônicos",
            1_899.00,
            "Fone over-ear com cancelamento de ruído ativo e até 30h de bateria.",
            vec!["fone", "headphone", "bluetooth", "audio"],
        ),
        Product::new(
            8,
            "Cadeira Gamer Razer Iskur",
            "Razer",
            "Móveis",
            2_199.00,
            "Cadeira ergonômica para gamers com suporte lombar integrado.",
            vec!["cadeira", "gamer", "ergonomica", "escritorio"],
        ),
    ];

    for product in products {
        engine.add_product(product);
    }
}
