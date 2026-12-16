//! Servidor local (só 127.0.0.1) e página preto/coral com ondas de
//! áudio desenhadas, balões de resumo e pílulas de tema.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::json;
use crate::nucleo::{falas_de_json, falas_demo, resumir, resumo_json};
use crate::PORTA;

pub fn pagina_html() -> &'static str {
    r#"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 205 · Escuta Ativa</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Inter,system-ui,sans-serif;color:#fff1f2;background:#070305;
background-image:radial-gradient(760px 440px at 85% -10%,rgba(244,63,94,.26),transparent 60%),radial-gradient(620px 500px at -10% 110%,rgba(255,122,89,.18),transparent 60%)}
header{display:flex;justify-content:space-between;align-items:center;padding:22px 34px;max-width:1280px;margin:auto}
.logo{display:flex;gap:14px;align-items:center}.bolha{width:46px;height:46px;border-radius:16px;background:linear-gradient(135deg,#fb7185,#e11d48);display:grid;place-items:center;font-weight:900;box-shadow:0 0 34px rgba(244,63,94,.55)}
h1{font-size:22px;margin:0}h1 small{display:block;color:#d99aa8;font-weight:500;font-size:13px;margin-top:2px}
.selo{border:1px solid rgba(251,113,133,.5);color:#fda4af;border-radius:999px;padding:7px 14px;font-size:12px}
main{display:grid;grid-template-columns:1fr 1fr;gap:22px;padding:6px 34px 34px;max-width:1280px;margin:auto}
@media(max-width:940px){main{grid-template-columns:1fr}}
.cartao{background:rgba(255,241,242,.05);border:1px solid rgba(253,164,175,.18);border-radius:26px;padding:22px;backdrop-filter:blur(18px)}
.onda{display:flex;align-items:center;gap:5px;height:92px;margin:4px 0 18px}
.onda i{flex:1;border-radius:999px;background:linear-gradient(to top,#e11d48,#fb7185,#ff7a59);animation:pulso 1.6s ease-in-out infinite}
@keyframes pulso{0%,100%{transform:scaleY(.55)}50%{transform:scaleY(1)}}
label{font-size:11px;letter-spacing:.14em;text-transform:uppercase;color:#d99aa8}
textarea{width:100%;margin:8px 0 16px;background:rgba(0,0,0,.5);border:1px solid rgba(253,164,175,.25);border-radius:16px;color:#fff;padding:14px;font-size:15px;min-height:230px;line-height:1.6;resize:vertical}
button.acao{width:100%;border:0;border-radius:999px;padding:16px;font-size:16px;font-weight:900;background:linear-gradient(90deg,#fb7185,#e11d48);color:#fff;cursor:pointer}
.pilulas{display:flex;flex-wrap:wrap;gap:9px;margin:10px 0 16px}
.pilula{border:1px solid rgba(251,113,133,.55);color:#fecdd3;border-radius:999px;padding:8px 16px;font-size:14px;background:rgba(244,63,94,.12)}
.pilula b{color:#fb7185}
.balao{position:relative;background:rgba(244,63,94,.13);border:1px solid rgba(251,113,133,.4);border-radius:20px;padding:16px 18px;line-height:1.6;margin-bottom:16px}
.balao:after{content:"";position:absolute;left:34px;bottom:-9px;width:16px;height:16px;background:inherit;border-right:1px solid rgba(251,113,133,.4);border-bottom:1px solid rgba(251,113,133,.4);transform:rotate(45deg)}
.balao.neutro{background:rgba(255,255,255,.05);border-color:rgba(255,255,255,.14)}
.nota{display:flex;align-items:baseline;gap:14px}.nota b{font-size:64px;line-height:1;background:linear-gradient(90deg,#fda4af,#ff7a59);-webkit-background-clip:text;background-clip:text;color:transparent}
.nota span{color:#d99aa8}
ul{line-height:1.65;color:#ffe4e6;padding-left:19px}
footer{color:#a97682;text-align:center;padding:0 20px 28px;font-size:13px}
</style></head><body>
<header><div class="logo"><div class="bolha">205</div><h1>Escuta Ativa<small>ouvir, resumir e confirmar entendimento</small></h1></div><span class="selo">local · privado · 127.0.0.1:2050</span></header>
<main>
<section class="cartao">
<div class="onda" id="onda"></div>
<label>Conversa (uma fala por linha, “Nome: texto”)</label>
<textarea id="conversa">Ana: Estou preocupada com o prazo do relatório, porque os dados de vendas ainda não chegaram.
Bruno: Se entendi bem, o problema é o prazo do relatório por falta dos dados de vendas. O que você precisa de mim?
Ana: Preciso dos dados de vendas até quarta. Eu vou preparar a estrutura do relatório hoje.
Bruno: Eu envio os dados de vendas na terça à tarde, fica comigo. Como você quer receber, planilha ou sistema?
Ana: Planilha está ótimo, obrigada! Ainda precisamos decidir quem apresenta o relatório para a diretoria.
Bruno: Resumindo: prazo do relatório na sexta, dados na terça, apresentação ainda em aberto. É isso?</textarea>
<button class="acao" id="resumir">Ouvir e resumir</button>
</section>
<section class="cartao">
<div class="nota"><b id="nota">–</b><span id="clima">nota de escuta</span></div>
<div class="pilulas" id="temas"></div>
<div class="balao" id="confirmacao">A frase de confirmação aparece aqui.</div>
<div class="balao neutro" id="resumo">O resumo aparece aqui.</div>
<label>Compromissos</label><ul id="compromissos"></ul>
<label>Pendências</label><ul id="pendencias"></ul>
</section>
</main>
<footer>Nada sai da sua máquina: cole só o que você pode compartilhar consigo mesmo(a). Senhas e tokens são mascarados.</footer>
<script>
const onda=document.getElementById("onda");
[38,64,88,52,96,70,44,82,58,100,66,40,78,92,50,72,60,86,46,68,54,80,42,62].forEach((h,i)=>{
 const barra=document.createElement("i");barra.style.height=h+"%";barra.style.animationDelay=(i*70)+"ms";onda.appendChild(barra)});
async function resumir(){
 const falas=document.getElementById("conversa").value.split("\n").filter(l=>l.trim()).map(l=>{
  const i=l.indexOf(":");return i>0?{quem:l.slice(0,i).trim(),texto:l.slice(i+1).trim()}:{quem:"Alguém",texto:l.trim()}});
 const r=await fetch("/api/resumir",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify({falas})});
 const d=await r.json();
 document.getElementById("nota").textContent=d.nota_escuta;
 document.getElementById("clima").textContent="nota de escuta · clima "+d.clima+" · "+d.perguntas_abertas+" pergunta(s) aberta(s), "+d.reflexoes+" reflexão(ões)";
 document.getElementById("temas").innerHTML=d.temas.map(t=>'<span class="pilula">'+t.tema+" <b>"+t.vezes+"×</b></span>").join("");
 document.getElementById("confirmacao").textContent="“"+d.confirmacao+"”";
 document.getElementById("resumo").textContent=d.resumo;
 document.getElementById("compromissos").innerHTML=(d.compromissos.length?d.compromissos:["nenhum detectado"]).map(c=>"<li>"+c+"</li>").join("");
 document.getElementById("pendencias").innerHTML=(d.pendencias.length?d.pendencias:["nenhuma detectada"]).map(c=>"<li>"+c+"</li>").join("");
}
document.getElementById("resumir").onclick=resumir;resumir();
</script></body></html>"#
}

fn responder(stream: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn atender(mut stream: TcpStream) {
    let mut buffer = Vec::new();
    let mut pedaco = [0u8; 4096];
    // lê cabeçalhos e corpo (limite de 64 KiB)
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buffer.extend_from_slice(&pedaco[..n]);
                let texto = String::from_utf8_lossy(&buffer);
                if let Some(pos) = texto.find("\r\n\r\n") {
                    let cabecalhos = &texto[..pos];
                    let tamanho: usize = cabecalhos.lines()
                        .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok()))
                        .unwrap_or(0);
                    if buffer.len() >= pos + 4 + tamanho.min(65536) {
                        break;
                    }
                }
                if buffer.len() > 70000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buffer).to_string();
    let mut partes = texto.splitn(2, "\r\n\r\n");
    let cabecalhos = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalhos.lines().next().unwrap_or("").split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let caminho = linha.next().unwrap_or("/");

    match (metodo, caminho) {
        ("GET", "/") => responder(&mut stream, "200 OK", "text/html; charset=utf-8", pagina_html()),
        ("GET", "/api/health") => responder(&mut stream, "200 OK", "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara205\",\"porta\":{PORTA}}}")),
        ("GET", "/api/demo") => responder(&mut stream, "200 OK", "application/json; charset=utf-8",
            &resumo_json(&resumir(&falas_demo()))),
        ("POST", "/api/resumir") => {
            match json::analisar(corpo).and_then(|v| falas_de_json(&v)) {
                Ok(falas) => responder(&mut stream, "200 OK", "application/json; charset=utf-8",
                    &resumo_json(&resumir(&falas))),
                Err(_) => responder(&mut stream, "400 Bad Request", "application/json; charset=utf-8",
                    "{\"erro\":\"JSON inválido: esperava {\\\"falas\\\":[{\\\"quem\\\",\\\"texto\\\"}]}\"}"),
            }
        }
        (_, "/api/resumir") => responder(&mut stream, "405 Method Not Allowed",
            "application/json; charset=utf-8", "{\"erro\":\"use POST\"}"),
        _ => responder(&mut stream, "404 Not Found", "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}"),
    }
}

/// Loop de atendimento sobre um listener já aberto (testável em porta 0).
pub fn atender_em(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            std::thread::spawn(move || atender(stream));
        }
    }
}

pub fn servir() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 205 · Escuta Ativa em http://127.0.0.1:{PORTA} (Ctrl+C para parar)");
    atender_em(listener);
    Ok(())
}
