// ============================================================
// Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore
// Autor: Guilherme Oliveira Silva Santos
// RA: 143422
// Disciplina: Data Structures Strategy and Implementation
// ============================================================

use megastore_lib::{populate_demo_catalog, SearchEngine};
use std::io::{self, Write};

fn print_header() {
    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║     MegaStore - Sistema de Busca Otimizado de Produtos   ║");
    println!("║  Autor : Guilherme Oliveira Silva Santos  RA: 143422      ║");
    println!("╚══════════════════════════════════════════════════════════╝");
    println!();
}

fn print_menu() {
    println!("┌─────────────────── MENU ───────────────────┐");
    println!("│ 1. Buscar por nome                          │");
    println!("│ 2. Buscar por marca                         │");
    println!("│ 3. Buscar por categoria                     │");
    println!("│ 4. Buscar por tag                           │");
    println!("│ 5. Buscar em todos os campos                │");
    println!("│ 6. Buscar por faixa de preço                │");
    println!("│ 7. Buscar por ID                            │");
    println!("│ 8. Listar todos os produtos                 │");
    println!("│ 0. Sair                                     │");
    println!("└─────────────────────────────────────────────┘");
    print!("Escolha: ");
    io::stdout().flush().unwrap();
}

fn read_line() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn main() {
    let mut engine = SearchEngine::new();
    populate_demo_catalog(&mut engine);

    print_header();
    println!(
        "Catálogo carregado com {} produtos.\n",
        engine.total_products()
    );

    loop {
        print_menu();
        let choice = read_line();

        match choice.as_str() {
            "1" => {
                print!("Digite o nome (ou parte dele): ");
                io::stdout().flush().unwrap();
                let query = read_line();
                let results = engine.search_by_name(&query);
                print_results(&results, &query);
            }
            "2" => {
                print!("Digite a marca: ");
                io::stdout().flush().unwrap();
                let query = read_line();
                let results = engine.search_by_brand(&query);
                print_results(&results, &query);
            }
            "3" => {
                print!("Digite a categoria: ");
                io::stdout().flush().unwrap();
                let query = read_line();
                let results = engine.search_by_category(&query);
                print_results(&results, &query);
            }
            "4" => {
                print!("Digite a tag: ");
                io::stdout().flush().unwrap();
                let query = read_line();
                let results = engine.search_by_tag(&query);
                print_results(&results, &query);
            }
            "5" => {
                print!("Digite o termo de busca: ");
                io::stdout().flush().unwrap();
                let query = read_line();
                let results = engine.search_all(&query);
                print_results(&results, &query);
            }
            "6" => {
                print!("Preço mínimo (R$): ");
                io::stdout().flush().unwrap();
                let min: f64 = read_line().parse().unwrap_or(0.0);
                print!("Preço máximo (R$): ");
                io::stdout().flush().unwrap();
                let max: f64 = read_line().parse().unwrap_or(f64::MAX);
                let results = engine.search_by_price_range(min, max);
                println!("\n{} resultado(s) encontrado(s):", results.len());
                for p in &results {
                    println!(
                        "  [{}] {} | {} | R$ {:.2}",
                        p.id, p.name, p.brand, p.price
                    );
                }
                println!();
            }
            "7" => {
                print!("Digite o ID do produto: ");
                io::stdout().flush().unwrap();
                let id: u64 = read_line().parse().unwrap_or(0);
                match engine.get_by_id(id) {
                    Some(p) => {
                        println!("\n✓ Produto encontrado:");
                        print_product(p);
                    }
                    None => println!("\n✗ Produto com ID {} não encontrado.\n", id),
                }
            }
            "8" => {
                println!("\n=== Todos os produtos ({}) ===", engine.total_products());
                // Busca todos usando categoria vazia não funciona; usamos preço range total
                let all = engine.search_by_price_range(0.0, f64::MAX);
                for p in all {
                    println!(
                        "  [{}] {} | {} | {} | R$ {:.2}",
                        p.id, p.name, p.brand, p.category, p.price
                    );
                }
                println!();
            }
            "0" => {
                println!("Encerrando o sistema. Até logo!");
                break;
            }
            _ => println!("Opção inválida. Tente novamente.\n"),
        }
    }
}

fn print_results(results: &[&megastore_lib::Product], query: &str) {
    println!();
    if results.is_empty() {
        println!("✗ Nenhum produto encontrado para \"{}\".", query);
    } else {
        println!("✓ {} resultado(s) para \"{}\":", results.len(), query);
        for p in results {
            print_product(p);
        }
    }
    println!();
}

fn print_product(p: &megastore_lib::Product) {
    println!("  ┌─ ID: {}", p.id);
    println!("  │  Nome     : {}", p.name);
    println!("  │  Marca    : {}", p.brand);
    println!("  │  Categoria: {}", p.category);
    println!("  │  Preço    : R$ {:.2}", p.price);
    println!("  │  Tags     : {}", p.tags.join(", "));
    println!("  └─ Descrição: {}", p.description);
}
