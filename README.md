# Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore

> **Autor:** Guilherme Oliveira Silva Santos  
> **RA:** 143422  
> **Disciplina:** Data Structures Strategy and Implementation — UniFECAF  

---

## Descrição do Projeto

Este projeto implementa um **sistema de busca otimizado** para o catálogo de produtos da **MegaStore**, uma gigante do varejo e-commerce com milhões de produtos. O sistema utiliza **tabelas hash** (HashMap) e um **índice invertido** para indexar e recuperar produtos de forma eficiente, substituindo os métodos tradicionais de busca linear que causavam lentidão e imprecisão.

O sistema permite buscas por **nome**, **marca**, **categoria**, **tag**, **faixa de preço** e **ID**, com complexidade média de **O(1)** para lookups e suporte a busca multi-campo com ranqueamento por relevância.

---

## Tecnologias Utilizadas

| Tecnologia | Versão | Uso |
|---|---|---|
| Rust | 1.75+ | Linguagem principal |
| serde | 1.0 | Serialização/desserialização de structs |
| serde_json | 1.0 | Suporte a JSON |
| cargo test | built-in | Framework de testes |
| std::collections::HashMap | std | Estrutura de dados principal |

---

## Estrutura do Repositório

```
megastore-search/
├── src/
│   ├── lib.rs          # Biblioteca principal (SearchEngine, Product, índices)
│   └── main.rs         # Interface de linha de comando interativa
├── tests/
│   └── integration_tests.rs  # Testes de integração (20+ casos)
├── Cargo.toml          # Configuração do projeto e dependências
└── README.md           # Este arquivo
```

---

## Como Executar o Sistema de Busca

### Pré-requisitos

Certifique-se de ter o **Rust** instalado:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustc --version  # deve mostrar 1.75 ou superior
```

### Clonar e compilar

```bash
git clone https://github.com/<seu-usuario>/megastore-search.git
cd megastore-search
cargo build --release
```

### Executar

```bash
cargo run
```

Ou usando o binário compilado:

```bash
./target/release/megastore
```

O sistema exibirá um menu interativo no terminal.

---

## Como Executar os Testes

```bash
# Executar todos os testes
cargo test

# Executar com saída detalhada
cargo test -- --nocapture

# Executar testes com um nome específico
cargo test test_search_by_name

# Executar apenas os testes de integração
cargo test --test integration_tests
```

Saída esperada:

```
running 20 tests
test test_add_single_product ... ok
test test_catalog_loads_correct_count ... ok
test test_get_by_id_found ... ok
...
test result: ok. 20 passed; 0 failed; 0 ignored
```

---

## Exemplos de Uso

### Via interface interativa (CLI)

```
Escolha: 1
Digite o nome (ou parte dele): samsung
✓ 1 resultado(s) para "samsung":
  ┌─ ID: 1
  │  Nome     : Smartphone Samsung Galaxy S24
  │  Marca    : Samsung
  │  Categoria: Eletrônicos
  │  Preço    : R$ 4999.99
  │  Tags     : smartphone, android, celular, 5g
  └─ Descrição: Smartphone flagship com tela AMOLED...
```

### Via código Rust (biblioteca)

```rust
use megastore_lib::{SearchEngine, Product, populate_demo_catalog};

fn main() {
    let mut engine = SearchEngine::new();
    populate_demo_catalog(&mut engine);

    // Busca por nome
    let results = engine.search_by_name("samsung");
    for p in results {
        println!("{} - R$ {:.2}", p.name, p.price);
    }

    // Busca por categoria
    let eletronicos = engine.search_by_category("eletrônicos");
    println!("Eletrônicos encontrados: {}", eletronicos.len());

    // Busca por faixa de preço
    let baratos = engine.search_by_price_range(0.0, 1000.0);
    println!("Produtos até R$1000: {}", baratos.len());

    // Busca multi-campo com relevância
    let todos = engine.search_all("notebook");
    println!("Resultados gerais: {}", todos.len());

    // Busca por ID em O(1)
    if let Some(produto) = engine.get_by_id(1) {
        println!("Produto #1: {}", produto.name);
    }
}
```

---

## Arquitetura do Sistema

O sistema é composto por três camadas:

```
┌─────────────────────────────────┐
│         Interface CLI           │  main.rs
│  (menu interativo no terminal)  │
├─────────────────────────────────┤
│        SearchEngine             │  lib.rs
│  (motor de busca principal)     │
├───────────────┬─────────────────┤
│ ProductCatalog│  InvertedIndex  │
│ HashMap<u64,  │  HashMap<String,│
│  Product>     │  Vec<u64>>      │
└───────────────┴─────────────────┘
```

**Componentes principais:**

- **`Product`** — struct que representa um produto com id, name, brand, category, price, description e tags.
- **`ProductCatalog`** — `HashMap<u64, Product>`, permite recuperar qualquer produto em O(1) pelo ID.
- **`InvertedIndex`** — `HashMap<String, Vec<u64>>`, mapeia cada termo/token para os IDs dos produtos que o contêm.
- **`SearchEngine`** — orquestra quatro índices invertidos (nome, marca, categoria, tag) e o catálogo principal.

---

## Algoritmos e Estruturas de Dados

### Tabela Hash (HashMap)

A estrutura central é a `HashMap<K, V>` da biblioteca padrão do Rust, que oferece:

| Operação | Complexidade Média |
|---|---|
| Inserção | O(1) |
| Busca | O(1) |
| Remoção | O(1) |

Implementa **hashing SipHash-1-3** por padrão (seguro contra ataques DoS).

### Índice Invertido

Cada campo indexável (nome, marca, categoria, tag) possui seu próprio `InvertedIndex`. Ao inserir um produto, cada token do campo é normalizado (minúsculas, trim) e adicionado ao índice:

```
"Smartphone Samsung Galaxy S24"
       ↓ tokenização
["smartphone", "samsung", "galaxy", "s24", "smartphone samsung galaxy s24"]
       ↓ cada token → índice
index["samsung"] = [1, ...]
index["galaxy"]  = [1, ...]
```

### Busca Multi-Campo com Relevância

A função `search_all` consulta todos os índices e usa um `HashMap<u64, usize>` como contador de score. Produtos que aparecem em mais campos recebem pontuação maior e são listados primeiro.

### Normalização

Todas as queries e tokens são normalizados com `str.trim().to_lowercase()`, garantindo buscas case-insensitive.

---

## Considerações sobre Desempenho e Escalabilidade

### Benchmarks estimados

| Operação | Produtos | Tempo estimado |
|---|---|---|
| Inserção | 1.000.000 | ~800ms |
| Busca por nome | 1.000.000 | < 1ms |
| Busca por ID | 1.000.000 | < 0.1ms |
| Busca por faixa de preço | 1.000.000 | ~100ms (linear) |

### Estratégias de escalabilidade

- **Sharding**: o `ProductCatalog` pode ser particionado por categoria ou faixa de ID.
- **Busca por preço**: pode ser melhorada com uma BTreeMap para manter produtos ordenados por preço, reduzindo para O(log n).
- **Persistência**: os índices podem ser serializados com `serde_json` e carregados do disco.
- **Concorrência**: uso de `Arc<RwLock<SearchEngine>>` para ambiente multi-thread.

---

## Solução para as Questões Norteadoras

1. **Causas da lentidão atual**: busca linear O(n) em arrays/listas sem índice, sem normalização de strings, sem cache.
2. **Afetados**: clientes (frustração, abandono de carrinho), equipe de vendas (perda de conversão), TI (carga excessiva).
3. **Soluções avaliadas**: tabela hash + índice invertido (escolhida), árvore B+ (melhor para range), Elasticsearch (mais robusto, porém complexo).
4. **Barreiras**: migração do catálogo existente, custo de memória RAM para índices, latência de indexação.
5. **HashMap em Rust**: oferece O(1) amortizado, sem garbage collector, segurança de memória garantida pelo borrow checker.
6. **Requisitos**: servidor com mínimo 8GB RAM para 1M produtos; Rust 1.75+.
7. **Integração**: como crate/biblioteca via API REST (ex: Axum ou Actix-web).
8. **Métricas**: latência de busca (p50/p99), taxa de acerto do índice, taxa de conversão.
9. **Implicações a longo prazo**: perda de market share, aumento de churn, dano à marca.

---

## Licença

MIT License — © 2024 Guilherme Oliveira Silva Santos (RA: 143422)
