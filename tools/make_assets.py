#!/usr/bin/env python3
"""Gera logo.svg, print.png e demo.gif do ARA 205 (PIL, offline)."""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")
os.makedirs(RAIZ, exist_ok=True)
FUNDO, CORAL, ROSA, TEXTO, MUTED = (7, 3, 5), (244, 63, 94), (251, 113, 133), (255, 241, 242), (217, 154, 168)


def fonte(tamanho, negrito=False):
    caminho = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(caminho, tamanho) if os.path.exists(caminho) else ImageFont.load_default()


def logo():
    svg = """<svg xmlns="http://www.w3.org/2000/svg" width="240" height="240" viewBox="0 0 240 240">
<defs><linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fb7185"/><stop offset="1" stop-color="#e11d48"/></linearGradient></defs>
<rect x="14" y="14" width="212" height="212" rx="52" fill="#0d0508"/>
<g fill="url(#g)">
<rect x="48" y="96" width="16" height="48" rx="8"/><rect x="76" y="72" width="16" height="96" rx="8"/>
<rect x="104" y="48" width="16" height="144" rx="8"/><rect x="132" y="80" width="16" height="80" rx="8"/>
<rect x="160" y="104" width="16" height="32" rx="8"/>
</g>
</svg>
"""
    with open(os.path.join(RAIZ, "logo.svg"), "w", encoding="utf-8") as f:
        f.write(svg)


def tela(progresso=1.0, fase=0.0):
    img = Image.new("RGB", (1200, 760), FUNDO)
    d = ImageDraw.Draw(img, "RGBA")
    for i in range(90, 0, -6):
        d.ellipse([1080 - i * 3, -i * 3, 1080 + i * 3, i * 3], fill=(244, 63, 94, 4))
    d.rounded_rectangle([36, 30, 96, 90], 18, fill=CORAL)
    d.text((66, 60), "205", font=fonte(24, True), fill=(255, 255, 255), anchor="mm")
    d.text((112, 38), "Escuta Ativa", font=fonte(30, True), fill=TEXTO)
    d.text((112, 74), "ouvir, resumir e confirmar entendimento", font=fonte(18), fill=MUTED)
    d.rounded_rectangle([900, 38, 1164, 82], 22, outline=(190, 90, 110))
    d.text((1032, 60), "local · privado · 2050", font=fonte(17), fill=(253, 164, 175), anchor="mm")
    # cartão da conversa com onda de áudio
    d.rounded_rectangle([36, 120, 590, 700], 26, fill=(255, 241, 242, 13), outline=(253, 164, 175, 50))
    alturas = [38, 64, 88, 52, 96, 70, 44, 82, 58, 100, 66, 40, 78, 92, 50, 72, 60, 86, 46, 68]
    for i, h in enumerate(alturas):
        escala = 0.55 + 0.45 * abs(math.sin(fase + i * 0.7))
        altura = h * escala
        x = 66 + i * 25
        d.rounded_rectangle([x, 196 - altura / 2, x + 13, 196 + altura / 2], 6, fill=ROSA)
    d.text((62, 262), "CONVERSA", font=fonte(14, True), fill=MUTED)
    d.rounded_rectangle([62, 290, 564, 566], 16, fill=(0, 0, 0, 140), outline=(253, 164, 175, 60))
    falas = ("Ana: preocupada com o prazo do\nrelatório, dados de vendas não\nchegaram.\n"
             "Bruno: se entendi bem, o problema\né o prazo. O que você precisa?\n"
             "Ana: dados até quarta. Eu vou\npreparar a estrutura hoje.\n"
             "Bruno: eu envio na terça, fica\ncomigo.")
    d.multiline_text((84, 312), falas, font=fonte(20), fill=TEXTO, spacing=7)
    d.rounded_rectangle([62, 592, 564, 656], 32, fill=CORAL)
    d.text((313, 624), "Ouvir e resumir", font=fonte(22, True), fill=(255, 255, 255), anchor="mm")
    # painel de resumo
    d.rounded_rectangle([622, 120, 1164, 700], 26, fill=(255, 241, 242, 13), outline=(253, 164, 175, 50))
    d.text((654, 150), str(int(94 * progresso)), font=fonte(72, True), fill=ROSA)
    d.text((770, 196), "nota de escuta · clima equilibrado", font=fonte(18), fill=MUTED)
    temas = [("dados", 5), ("relatório", 5), ("vendas", 4), ("prazo", 3)]
    x = 654
    for tema, vezes in temas:
        largura = 128 + len(tema) * 4
        d.rounded_rectangle([x, 248, x + largura, 294], 23, fill=(244, 63, 94, 34), outline=(251, 113, 133, 140))
        d.text((x + largura / 2, 271), f"{tema} {vezes}×", font=fonte(18, True), fill=(254, 205, 211), anchor="mm")
        x += largura + 14
        if x > 1000:
            x = 654
    d.rounded_rectangle([654, 330, 1132, 478], 20, fill=(244, 63, 94, 36), outline=(251, 113, 133, 110))
    confirmacao = ("“Se entendi bem, os pontos centrais\nsão: dados, relatório, vendas, prazo.\n"
                   "Ficou combinado: Ana prepara a\nestrutura, Bruno envia os dados.\nÉ isso?”")
    d.multiline_text((680, 350), confirmacao[:int(len(confirmacao) * progresso)],
                     font=fonte(20), fill=TEXTO, spacing=7)
    d.text((654, 506), "COMPROMISSOS", font=fonte(14, True), fill=MUTED)
    for i, c in enumerate(["• Ana: preparar a estrutura hoje", "• Bruno: enviar os dados na terça"]):
        d.text((654, 536 + i * 36), c, font=fonte(19), fill=(255, 228, 230))
    d.text((654, 622), "PENDÊNCIAS", font=fonte(14, True), fill=MUTED)
    d.text((654, 652), "• quem apresenta para a diretoria", font=fonte(19), fill=(255, 228, 230))
    return img


def main():
    logo()
    tela(1.0, 0.6).save(os.path.join(RAIZ, "print.png"))
    quadros = [tela(p / 11, p * 0.55).resize((800, 507)) for p in range(12)]
    quadros += [quadros[-1]] * 6
    quadros[0].save(os.path.join(RAIZ, "demo.gif"), save_all=True, append_images=quadros[1:],
                    duration=130, loop=0, optimize=True)
    print("assets do ara205 gerados em", RAIZ)


if __name__ == "__main__":
    main()
