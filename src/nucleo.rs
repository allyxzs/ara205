//! Núcleo da escuta ativa: temas, sentimentos, compromissos,
//! perguntas, reflexões, resumo e frase de confirmação.

use std::collections::BTreeMap;

use crate::json::{self, Valor};

#[derive(Debug, Clone, PartialEq)]
pub struct Fala {
    pub quem: String,
    pub texto: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resumo {
    pub falas: usize,
    pub palavras: usize,
    pub participantes: Vec<(String, usize)>, // nome, % das palavras
    pub temas: Vec<(String, usize)>,
    pub clima: String,
    pub positivos: usize,
    pub negativos: usize,
    pub compromissos: Vec<String>,
    pub pendencias: Vec<String>,
    pub perguntas_abertas: usize,
    pub perguntas_fechadas: usize,
    pub reflexoes: usize,
    pub nota_escuta: i32,
    pub resumo: String,
    pub confirmacao: String,
    pub sugestoes: Vec<String>,
    pub segredos_mascarados: usize,
}

const PARADAS: &[&str] = &[
    "para", "com", "que", "uma", "uns", "umas", "dos", "das", "por", "pelo", "pela",
    "mais", "mas", "como", "quando", "onde", "isso", "esse", "essa", "este", "esta",
    "aquele", "aquela", "muito", "muita", "também", "tambem", "então", "entao",
    "sobre", "depois", "antes", "ainda", "agora", "hoje", "amanhã", "amanha",
    "porque", "pois", "assim", "aqui", "ali", "você", "voce", "gente", "coisa",
    "acho", "vou", "vai", "ser", "ter", "está", "esta", "estão", "foi", "são",
    "não", "nao", "sim", "bem", "mal", "só", "so", "já", "ja", "se", "eu", "ele",
    "ela", "nós", "nos", "meu", "minha", "seu", "sua", "nosso", "nossa", "dele",
    "dela", "tudo", "nada", "cada", "outro", "outra", "mesmo", "mesma", "pode",
    "quer", "precisa", "preciso", "fazer", "feito", "vez", "dia", "dias",
];
const POSITIVOS: &[&str] = &["ótimo", "otimo", "bom", "boa", "feliz", "obrigado", "obrigada",
    "agradeço", "agradeco", "animado", "animada", "confiante", "tranquilo", "tranquila",
    "gostei", "adoro", "excelente", "maravilha", "consegui", "deu certo"];
const NEGATIVOS: &[&str] = &["preocupado", "preocupada", "cansado", "cansada", "frustrado",
    "frustrada", "triste", "ansioso", "ansiosa", "medo", "difícil", "dificil",
    "problema", "atraso", "atrasado", "sobrecarregado", "sobrecarregada", "raiva",
    "decepcionado", "decepcionada", "não consigo", "nao consigo"];
const COMPROMISSO: &[&str] = &["eu vou", "vou enviar", "vou fazer", "vou preparar",
    "eu faço", "eu faco", "eu envio", "fica comigo", "me comprometo", "eu cuido",
    "eu reviso", "eu ligo", "eu entrego", "eu assumo"];
const PENDENCIA: &[&str] = &["precisamos decidir", "ainda não decidimos", "ainda nao decidimos",
    "pendente", "falta definir", "não sei ainda", "nao sei ainda", "em aberto",
    "precisa decidir", "fica para depois"];
const REFLEXAO: &[&str] = &["se entendi bem", "entendi que", "você quer dizer", "voce quer dizer",
    "parece que você", "parece que voce", "ou seja", "resumindo", "pelo que ouvi"];
const ABERTA: &[&str] = &["como ", "o que ", "qual ", "quais ", "quando ", "onde ",
    "por que ", "porque você", "de que forma", "me conta", "me fala mais"];

/// Mascara senha/token/`sk-…`/`Bearer …` e conta quantos escondeu.
pub fn mascarar(texto: &str) -> (String, usize) {
    let mut saida = String::with_capacity(texto.len());
    let mut mascarados = 0;
    for palavra in texto.split_inclusive(char::is_whitespace) {
        let limpa = palavra.trim();
        let baixo = limpa.to_lowercase();
        let eh_sk = baixo.starts_with("sk-") && limpa.len() >= 11;
        if eh_sk {
            mascarados += 1;
            saida.push_str(&palavra.replace(limpa, "•••"));
        } else {
            saida.push_str(palavra);
        }
    }
    // pares rotulo: valor / rotulo=valor e Bearer valor
    let mut resultado = String::with_capacity(saida.len());
    let palavras: Vec<&str> = saida.split(' ').collect();
    let mut i = 0;
    while i < palavras.len() {
        let p = palavras[i];
        let baixo = p.to_lowercase();
        let rotulo = ["senha:", "senha=", "token:", "token=", "segredo:", "segredo=",
                      "api_key:", "api-key:", "secret:", "secret="]
            .iter().any(|r| baixo.starts_with(r));
        if rotulo && p.trim_end_matches([':', '=']).len() == p.len() - 1 && i + 1 < palavras.len() {
            resultado.push_str(p);
            resultado.push_str(" •••");
            mascarados += 1;
            i += 2;
        } else if baixo == "bearer" && i + 1 < palavras.len() {
            resultado.push_str("Bearer •••");
            mascarados += 1;
            i += 2;
        } else if rotulo {
            // valor grudado no rótulo: senha:abc123
            if let Some(pos) = p.find([':', '=']) {
                resultado.push_str(&p[..=pos]);
                resultado.push_str(" •••");
                mascarados += 1;
            } else {
                resultado.push_str(p);
            }
            i += 1;
        } else {
            resultado.push_str(p);
            i += 1;
        }
        if i < palavras.len() {
            resultado.push(' ');
        }
    }
    (resultado, mascarados)
}

fn frases(texto: &str) -> Vec<String> {
    texto.split(['.', '!', '?', '\n'])
        .map(|f| f.trim().to_string())
        .filter(|f| !f.is_empty())
        .collect()
}

fn contar_ocorrencias(baixo: &str, termos: &[&str]) -> usize {
    termos.iter().map(|t| baixo.matches(t).count()).sum()
}

pub fn falas_de_json(valor: &Valor) -> Result<Vec<Fala>, String> {
    let lista = valor.campo("falas").and_then(|v| v.como_lista())
        .ok_or("esperava {\"falas\":[{\"quem\",\"texto\"},...]}")?;
    let mut falas = Vec::new();
    for item in lista {
        let quem = item.campo("quem").and_then(|v| v.como_texto()).unwrap_or("Alguém");
        let texto = item.campo("texto").and_then(|v| v.como_texto()).unwrap_or("");
        if !texto.trim().is_empty() {
            falas.push(Fala { quem: quem.trim().to_string(), texto: texto.trim().to_string() });
        }
    }
    Ok(falas)
}

pub fn resumir(entrada: &[Fala]) -> Resumo {
    let mut mascarados = 0;
    let falas: Vec<Fala> = entrada.iter().map(|f| {
        let (quem, n1) = mascarar(&f.quem);
        let (texto, n2) = mascarar(&f.texto);
        mascarados += n1 + n2;
        Fala { quem, texto }
    }).collect();

    let palavras_total: usize = falas.iter().map(|f| f.texto.split_whitespace().count()).sum();
    let mut por_pessoa: BTreeMap<String, usize> = BTreeMap::new();
    for f in &falas {
        *por_pessoa.entry(f.quem.clone()).or_default() += f.texto.split_whitespace().count();
    }
    let mut participantes: Vec<(String, usize)> = por_pessoa.iter()
        .map(|(nome, n)| (nome.clone(), if palavras_total > 0 { n * 100 / palavras_total } else { 0 }))
        .collect();
    participantes.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    let mut frequencia: BTreeMap<String, usize> = BTreeMap::new();
    for f in &falas {
        for bruta in f.texto.to_lowercase().split(|c: char| !c.is_alphanumeric()) {
            let palavra = bruta.trim();
            if palavra.chars().count() >= 4 && !PARADAS.contains(&palavra) {
                *frequencia.entry(palavra.to_string()).or_default() += 1;
            }
        }
    }
    let mut temas: Vec<(String, usize)> = frequencia.into_iter().filter(|(_, n)| *n >= 2).collect();
    temas.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    temas.truncate(5);

    let tudo_baixo = falas.iter().map(|f| f.texto.to_lowercase()).collect::<Vec<_>>().join("\n");
    let positivos = contar_ocorrencias(&tudo_baixo, POSITIVOS);
    let negativos = contar_ocorrencias(&tudo_baixo, NEGATIVOS);
    let clima = if falas.is_empty() { "sem falas" }
        else if positivos > negativos + 1 { "positivo" }
        else if negativos > positivos + 1 { "tenso/preocupado" }
        else { "equilibrado" }.to_string();

    let mut compromissos = Vec::new();
    let mut pendencias = Vec::new();
    let mut perguntas_abertas = 0;
    let mut perguntas_fechadas = 0;
    for f in &falas {
        for frase in frases(&f.texto) {
            let baixo = frase.to_lowercase();
            if baixo.starts_with("resumindo") || baixo.starts_with("se entendi") {
                continue; // espelhamento não é compromisso/pendência novos
            }
            if COMPROMISSO.iter().any(|t| baixo.contains(t)) {
                compromissos.push(format!("{}: {}", f.quem, frase));
            }
            if PENDENCIA.iter().any(|t| baixo.contains(t)) {
                pendencias.push(format!("{}: {}", f.quem, frase));
            }
        }
        for trecho in f.texto.split('?') {
            let _ = trecho;
        }
        let interrogacoes = f.texto.matches('?').count();
        if interrogacoes > 0 {
            let baixo = f.texto.to_lowercase();
            if ABERTA.iter().any(|t| baixo.contains(t)) {
                perguntas_abertas += interrogacoes;
            } else {
                perguntas_fechadas += interrogacoes;
            }
        }
    }
    let reflexoes = contar_ocorrencias(&tudo_baixo, REFLEXAO);

    let maior_participacao = participantes.first().map(|(_, p)| *p as i32).unwrap_or(0);
    let mut nota: i32 = 38;
    nota += (perguntas_abertas as i32 * 7).min(21);
    nota += (reflexoes as i32 * 11).min(22);
    nota += if perguntas_fechadas > perguntas_abertas + 2 { -8 } else { 4 };
    nota += if participantes.len() >= 2 && maior_participacao <= 65 { 10 }
        else if maior_participacao > 85 { -12 } else { 0 };
    nota += if compromissos.is_empty() { 0 } else { 6 };
    if falas.is_empty() { nota = 0; }
    let nota_escuta = nota.clamp(0, 100);

    let nomes_temas: Vec<String> = temas.iter().map(|(t, _)| t.clone()).collect();
    let resumo = if falas.is_empty() {
        "Nenhuma fala para resumir ainda.".to_string()
    } else {
        format!(
            "Conversa com {} fala(s) e {} palavra(s). Temas centrais: {}. Clima {}. {} compromisso(s) e {} pendência(s).",
            falas.len(), palavras_total,
            if nomes_temas.is_empty() { "—".to_string() } else { nomes_temas.join(", ") },
            clima, compromissos.len(), pendencias.len()
        )
    };
    let confirmacao = if falas.is_empty() {
        String::new()
    } else {
        let mut texto = format!(
            "Se entendi bem, os pontos centrais são: {}.",
            if nomes_temas.is_empty() { "o que foi dito".to_string() } else { nomes_temas.join(", ") }
        );
        if !compromissos.is_empty() {
            texto.push_str(&format!(" Ficou combinado: {}.", compromissos.join("; ")));
        }
        if !pendencias.is_empty() {
            texto.push_str(&format!(" Ainda em aberto: {}.", pendencias.join("; ")));
        }
        texto.push_str(" É isso? Me corrige onde eu entendi errado.");
        texto
    };

    let mut sugestoes = Vec::new();
    if reflexoes == 0 && !falas.is_empty() {
        sugestoes.push("espelhe antes de responder: “se entendi bem, você quer dizer que…”".to_string());
    }
    if perguntas_abertas == 0 && !falas.is_empty() {
        sugestoes.push("troque perguntas de sim/não por abertas (como, o que, qual)".to_string());
    }
    if maior_participacao > 85 && participantes.len() >= 2 {
        sugestoes.push("uma pessoa falou quase tudo: convide a outra a completar".to_string());
    }
    if compromissos.is_empty() && !falas.is_empty() {
        sugestoes.push("feche com um compromisso concreto: quem faz o quê, até quando".to_string());
    }
    if mascarados > 0 {
        sugestoes.push("segredo detectado e mascarado: não compartilhe senha/token em conversa".to_string());
    }
    if sugestoes.is_empty() {
        sugestoes.push("escuta redonda: confirme o resumo em voz alta e agradeça".to_string());
    }

    Resumo {
        falas: falas.len(), palavras: palavras_total, participantes, temas, clima,
        positivos, negativos, compromissos, pendencias, perguntas_abertas,
        perguntas_fechadas, reflexoes, nota_escuta, resumo, confirmacao,
        sugestoes, segredos_mascarados: mascarados,
    }
}

pub fn falas_demo() -> Vec<Fala> {
    vec![
        Fala { quem: "Ana".into(), texto: "Estou preocupada com o prazo do relatório, porque os dados de vendas ainda não chegaram.".into() },
        Fala { quem: "Bruno".into(), texto: "Se entendi bem, o problema é o prazo do relatório por falta dos dados de vendas. O que você precisa de mim?".into() },
        Fala { quem: "Ana".into(), texto: "Preciso dos dados de vendas até quarta. Eu vou preparar a estrutura do relatório hoje.".into() },
        Fala { quem: "Bruno".into(), texto: "Eu envio os dados de vendas na terça à tarde, fica comigo. Como você quer receber, planilha ou sistema?".into() },
        Fala { quem: "Ana".into(), texto: "Planilha está ótimo, obrigada! Ainda precisamos decidir quem apresenta o relatório para a diretoria.".into() },
        Fala { quem: "Bruno".into(), texto: "Resumindo: prazo do relatório na sexta, dados na terça, apresentação ainda em aberto. É isso?".into() },
    ]
}

pub fn formatar(r: &Resumo) -> String {
    let mut s = String::new();
    s.push_str(&format!("ARA 205 · Escuta Ativa — {} fala(s), {} palavra(s)\n", r.falas, r.palavras));
    s.push_str(&format!("Nota de escuta: {}/100 · Clima: {} (positivos {}, negativos {})\n",
        r.nota_escuta, r.clima, r.positivos, r.negativos));
    s.push_str("Participação: ");
    s.push_str(&r.participantes.iter().map(|(n, p)| format!("{n} {p}%")).collect::<Vec<_>>().join(" · "));
    s.push('\n');
    s.push_str("Temas: ");
    s.push_str(&r.temas.iter().map(|(t, n)| format!("{t} ({n})")).collect::<Vec<_>>().join(", "));
    s.push('\n');
    s.push_str(&format!("Perguntas abertas: {} · fechadas: {} · reflexões: {}\n",
        r.perguntas_abertas, r.perguntas_fechadas, r.reflexoes));
    s.push_str("Compromissos:\n");
    if r.compromissos.is_empty() { s.push_str("  - nenhum detectado\n"); }
    for c in &r.compromissos { s.push_str(&format!("  - {c}\n")); }
    s.push_str("Pendências:\n");
    if r.pendencias.is_empty() { s.push_str("  - nenhuma detectada\n"); }
    for p in &r.pendencias { s.push_str(&format!("  - {p}\n")); }
    s.push_str(&format!("Resumo: {}\n", r.resumo));
    s.push_str(&format!("Confirmação sugerida: {}\n", r.confirmacao));
    s.push_str("Sugestões:\n");
    for x in &r.sugestoes { s.push_str(&format!("  - {x}\n")); }
    s.push_str(&format!("Segredos mascarados: {}\n", r.segredos_mascarados));
    s
}

pub fn demo_texto() -> String {
    format!("Demo determinística (dados fictícios, referência fixa 2026-12-16)\n\n{}",
        formatar(&resumir(&falas_demo())))
}

pub fn resumo_json(r: &Resumo) -> String {
    let lista_texto = |itens: &[String]| itens.iter()
        .map(|i| format!("\"{}\"", json::escapar(i))).collect::<Vec<_>>().join(",");
    let participantes = r.participantes.iter()
        .map(|(n, p)| format!("{{\"nome\":\"{}\",\"percentual\":{}}}", json::escapar(n), p))
        .collect::<Vec<_>>().join(",");
    let temas = r.temas.iter()
        .map(|(t, n)| format!("{{\"tema\":\"{}\",\"vezes\":{}}}", json::escapar(t), n))
        .collect::<Vec<_>>().join(",");
    format!(
        "{{\"falas\":{},\"palavras\":{},\"participantes\":[{}],\"temas\":[{}],\"clima\":\"{}\",\"positivos\":{},\"negativos\":{},\"compromissos\":[{}],\"pendencias\":[{}],\"perguntas_abertas\":{},\"perguntas_fechadas\":{},\"reflexoes\":{},\"nota_escuta\":{},\"resumo\":\"{}\",\"confirmacao\":\"{}\",\"sugestoes\":[{}],\"segredos_mascarados\":{}}}",
        r.falas, r.palavras, participantes, temas, json::escapar(&r.clima),
        r.positivos, r.negativos, lista_texto(&r.compromissos), lista_texto(&r.pendencias),
        r.perguntas_abertas, r.perguntas_fechadas, r.reflexoes, r.nota_escuta,
        json::escapar(&r.resumo), json::escapar(&r.confirmacao),
        lista_texto(&r.sugestoes), r.segredos_mascarados
    )
}
