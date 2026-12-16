//! Gráfico SVG dos temas da demo. Determinístico byte a byte.

use crate::nucleo::{falas_demo, resumir};

pub fn grafico_svg() -> String {
    let r = resumir(&falas_demo());
    let maior = r.temas.iter().map(|(_, n)| *n).max().unwrap_or(1);
    let cores = ["#fb7185", "#f43f5e", "#ff7a59", "#fda4af", "#e11d48"];
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"400\" viewBox=\"0 0 720 400\">\n");
    s.push_str("<rect width=\"720\" height=\"400\" rx=\"24\" fill=\"#0d0508\"/>\n");
    s.push_str("<text x=\"36\" y=\"52\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"700\" fill=\"#fff1f2\">ARA 205 · Escuta Ativa</text>\n");
    s.push_str("<text x=\"36\" y=\"80\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#d99aa8\">Temas mais ouvidos na conversa de demonstração</text>\n");
    for (i, (tema, vezes)) in r.temas.iter().enumerate() {
        let y = 122 + i * 52;
        let largura = vezes * 420 / maior;
        let cor = cores[i % cores.len()];
        s.push_str(&format!("<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#fff1f2\">{}</text>\n", y + 4, tema));
        s.push_str(&format!("<rect x=\"170\" y=\"{}\" width=\"420\" height=\"22\" rx=\"11\" fill=\"#2a0f16\"/>\n", y - 14));
        s.push_str(&format!("<rect x=\"170\" y=\"{}\" width=\"{}\" height=\"22\" rx=\"11\" fill=\"{}\"/>\n", y - 14, largura, cor));
        s.push_str(&format!("<text x=\"684\" y=\"{}\" font-family=\"sans-serif\" font-size=\"16\" font-weight=\"700\" fill=\"{}\" text-anchor=\"end\">{}</text>\n", y + 4, cor, vezes));
    }
    s.push_str(&format!("<text x=\"36\" y=\"378\" font-family=\"sans-serif\" font-size=\"13\" fill=\"#d99aa8\">Nota de escuta da demo: {}/100 · gerado pelo próprio ara205 (comando grafico)</text>\n", r.nota_escuta));
    s.push_str("</svg>\n");
    s
}
