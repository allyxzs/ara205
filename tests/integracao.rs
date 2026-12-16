use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use ara205::grafico::grafico_svg;
use ara205::json;
use ara205::nucleo::{demo_texto, falas_de_json, falas_demo, mascarar, resumir, Fala};
use ara205::web::atender_em;

#[test]
fn demo_temas_compromissos_e_confirmacao() {
    let r = resumir(&falas_demo());
    assert_eq!(r.falas, 6);
    let temas: Vec<&str> = r.temas.iter().map(|(t, _)| t.as_str()).collect();
    assert!(temas.contains(&"relatório"), "temas: {temas:?}");
    assert!(temas.contains(&"dados"), "temas: {temas:?}");
    assert_eq!(r.compromissos.len(), 2, "{:?}", r.compromissos);
    assert!(!r.pendencias.is_empty());
    assert!(r.confirmacao.starts_with("Se entendi bem"));
    assert!(r.confirmacao.contains("É isso?"));
    assert!(r.nota_escuta >= 75, "nota {}", r.nota_escuta);
    assert_eq!(r.participantes.len(), 2);
}

#[test]
fn perguntas_e_reflexoes_contam_na_nota() {
    let monologo = vec![Fala {
        quem: "Ana".into(),
        texto: "O projeto atrasou de novo e ninguém avisou nada sobre o projeto.".into(),
    }];
    let dialogo = vec![
        Fala { quem: "Ana".into(), texto: "O projeto atrasou de novo.".into() },
        Fala { quem: "Bruno".into(), texto: "Se entendi bem, o projeto atrasou sem aviso. Como posso ajudar?".into() },
    ];
    assert!(resumir(&dialogo).nota_escuta > resumir(&monologo).nota_escuta);
    assert_eq!(resumir(&dialogo).perguntas_abertas, 1);
    assert_eq!(resumir(&dialogo).reflexoes, 1);
}

#[test]
fn mascaramento_de_segredos() {
    let (texto, n) = mascarar("a senha: abc123 e o token sk-1234567890abcdef vazaram");
    assert_eq!(n, 2);
    assert!(!texto.contains("abc123") && !texto.contains("sk-1234"));
    let r = resumir(&[Fala { quem: "Ana".into(), texto: "minha senha:segredo123 não conta".into() }]);
    assert_eq!(r.segredos_mascarados, 1);
    assert!(!r.resumo.contains("segredo123") && !r.confirmacao.contains("segredo123"));
}

#[test]
fn vazio_e_determinismo() {
    let r = resumir(&[]);
    assert_eq!(r.nota_escuta, 0);
    assert_eq!(demo_texto(), demo_texto());
    assert!(demo_texto().contains("ARA 205"));
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().starts_with("<svg"));
}

#[test]
fn json_de_falas() {
    let valor = json::analisar(r#"{"falas":[{"quem":"Ana","texto":"Oi, tudo bem?"},{"quem":"Bruno","texto":"Tudo ótimo, obrigado!"}]}"#)
        .expect("JSON válido");
    let falas = falas_de_json(&valor).expect("falas válidas");
    assert_eq!(falas.len(), 2);
    assert!(json::analisar("{quebrado").is_err());
    assert!(falas_de_json(&json::analisar("{}").unwrap()).is_err());
}

fn requisitar(porta: u16, pedido: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", porta)).expect("conectar");
    stream.write_all(pedido.as_bytes()).expect("enviar");
    let mut resposta = String::new();
    stream.read_to_string(&mut resposta).expect("ler");
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("abrir porta");
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || atender_em(listener));

    let health = requisitar(porta, "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara205\""), "{health}");
    assert!(health.contains("\"porta\":2050"), "{health}");

    let demo = requisitar(porta, "GET /api/demo HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(demo.contains("\"nota_escuta\""), "{demo}");

    let corpo = r#"{"falas":[{"quem":"Ana","texto":"Como está o prazo do projeto?"},{"quem":"Bruno","texto":"Eu envio o projeto amanhã, fica comigo."}]}"#;
    let post = requisitar(porta, &format!(
        "POST /api/resumir HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        corpo.len(), corpo));
    assert!(post.contains("200 OK"), "{post}");
    assert!(post.contains("Bruno: Eu envio"), "{post}");

    let ruim = requisitar(porta, "POST /api/resumir HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 9\r\n\r\n{quebrado");
    assert!(ruim.contains("400"), "{ruim}");

    let pagina = requisitar(porta, "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(pagina.contains("Escuta Ativa"), "página sem título");
    assert!(pagina.contains("onda"), "página sem ondas de áudio");
}
