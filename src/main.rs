//! CLI do ARA 205 · Escuta Ativa.

use std::process::ExitCode;

use ara205::grafico::grafico_svg;
use ara205::json;
use ara205::nucleo::{demo_texto, falas_de_json, formatar, resumir};
use ara205::web::servir;
use ara205::VERSAO;

const USO: &str = "ARA 205 · Escuta Ativa — ouvir, resumir e confirmar entendimento\n\n\
Uso:\n  \
ara205 demo                      demonstração determinística offline\n  \
ara205 resumir <arquivo.json>    resume {\"falas\":[{\"quem\",\"texto\"},...]}\n  \
ara205 grafico [saida.svg]       gera o gráfico SVG dos temas da demo\n  \
ara205 serve                     página local em http://127.0.0.1:2050\n  \
ara205 --version                 versão\n\n\
Tudo roda local e privado: nada sai da sua máquina.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(String::as_str).unwrap_or("ajuda");
    match comando {
        "--version" | "-v" => println!("ara205 {VERSAO}"),
        "demo" => print!("{}", demo_texto()),
        "resumir" => {
            let Some(caminho) = args.get(1) else {
                eprintln!("uso: ara205 resumir <arquivo.json>");
                return ExitCode::from(2);
            };
            let conteudo = match std::fs::read_to_string(caminho) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("erro ao ler arquivo: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match json::analisar(&conteudo).and_then(|v| falas_de_json(&v)) {
                Ok(falas) => print!("{}", formatar(&resumir(&falas))),
                Err(e) => {
                    eprintln!("entrada inválida: {e}");
                    return ExitCode::FAILURE;
                }
            }
        }
        "grafico" => {
            let saida = args.get(1).map(String::as_str).unwrap_or("assets/grafico.svg");
            match std::fs::write(saida, grafico_svg()) {
                Ok(()) => println!("gráfico escrito em {saida}"),
                Err(e) => {
                    eprintln!("erro ao escrever gráfico: {e}");
                    return ExitCode::FAILURE;
                }
            }
        }
        "serve" => {
            if let Err(e) = servir() {
                eprintln!("erro no servidor: {e}");
                return ExitCode::FAILURE;
            }
        }
        "ajuda" | "--help" => println!("{USO}"),
        _ => {
            println!("{USO}");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
