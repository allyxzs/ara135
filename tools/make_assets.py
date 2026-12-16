#!/usr/bin/env python3
"""Gera assets/logo.svg, assets/print.png e assets/demo.gif com PIL.

Cena: azul-noite escuro, cartões grandes arredondados com acentos
neon coloridos (um por conceito), pílulas de idade e palco da
explicação. Conceitos reais do catálogo.
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 1100, 640
FUNDO = (10, 17, 34)
VIDRO = (27, 39, 69)
BORDA = (70, 90, 130)
TEXTO = (238, 244, 255)
MUTED = (157, 180, 216)

CONCEITOS = [
    ("Gravidade", "Física", (56, 189, 248)),
    ("Fotossíntese", "Natureza", (74, 222, 128)),
    ("Frações", "Matemática", (251, 191, 36)),
    ("Ciclo da Água", "Natureza", (34, 211, 238)),
    ("Eletricidade", "Física", (250, 204, 21)),
    ("Vulcões", "Terra", (251, 113, 133)),
    ("Sistema Solar", "Espaço", (167, 139, 250)),
    ("Corpo Humano", "Natureza", (244, 114, 182)),
]


def fonte(tamanho, negrito=False):
    nome = "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"
    for pasta in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        caminho = pasta + nome
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def cena(selecionado=0):
    img = Image.new("RGB", (L, A), FUNDO)
    dr = ImageDraw.Draw(img, "RGBA")
    dr.ellipse([-160, -240, 420, 200], fill=(29, 58, 110, 130))
    dr.ellipse([820, -200, 1260, 220], fill=(59, 29, 94, 120))
    dr.text((48, 32), "135", font=fonte(40, True), fill=(56, 189, 248))
    dr.text((148, 36), "Ensino para Crianças", font=fonte(36, True), fill=TEXTO)
    dr.text((48, 88), "conceitos difíceis em camadas por idade, com quiz",
            font=fonte(19), fill=MUTED)
    # Pílulas de idade
    x = 700
    for i, rotulo in enumerate(["4–6 anos", "7–9 anos", "10–12 anos"]):
        w = 104
        ativo = i == 1
        dr.rounded_rectangle([x, 40, x + w, 84], 22,
                             fill=(56, 189, 248) if ativo else (255, 255, 255, 16),
                             outline=None if ativo else BORDA, width=2)
        dr.text((x + 14, 52), rotulo, font=fonte(15, ativo),
                fill=(8, 18, 38) if ativo else (219, 234, 254))
        x += w + 10
    # Grade de cartões
    for i, (nome, area, cor) in enumerate(CONCEITOS):
        cx = 48 + (i % 4) * 256
        cy = 128 + (i // 4) * 148
        dr.rounded_rectangle([cx, cy, cx + 240, cy + 132], 26, fill=VIDRO,
                             outline=cor if i == selecionado else BORDA,
                             width=4 if i == selecionado else 2)
        dr.rounded_rectangle([cx + 20, cy + 18, cx + 72, cy + 70], 18, fill=cor)
        dr.text((cx + 34, cy + 28), nome[0], font=fonte(28, True),
                fill=(8, 18, 38))
        dr.text((cx + 20, cy + 82), nome, font=fonte(19, True), fill=TEXTO)
        dr.text((cx + 20, cy + 106), area, font=fonte(14), fill=MUTED)
    # Palco
    nome, area, cor = CONCEITOS[selecionado]
    dr.rounded_rectangle([48, 440, 1052, 592], 28, fill=VIDRO,
                         outline=BORDA, width=2)
    dr.text((80, 462), f"{area.upper()} · CAMADA 7–9 ANOS",
            font=fonte(14, True), fill=cor)
    dr.text((80, 486), nome, font=fonte(32, True), fill=TEXTO)
    frases = {
        0: "A Terra puxa tudo para perto dela — e a Lua gira ao redor sem cair.",
        1: "A folha cozinha com luz do Sol e solta o oxigênio que respiramos.",
        2: "Fração é pedaço de um todo dividido em partes iguais: 3 de 4.",
        3: "A água sobe invisível, vira nuvem e desce como chuva, sem parar.",
        4: "Elétrons correndo pelo fio levam energia até a lâmpada.",
        5: "Rocha derretida escapa pelas rachaduras da crosta da Terra.",
        6: "Oito planetas giram ao redor do Sol, presos pela gravidade.",
        7: "Coração-tambor, pulmões-balão e cérebro-chefe trabalhando juntos.",
    }
    dr.text((80, 534), frases[selecionado], font=fonte(19), fill=(219, 234, 254))
    dr.text((48, 606), "ARA 135 · 8 conceitos · 24 perguntas de quiz · 127.0.0.1:1350",
            font=fonte(14), fill=MUTED)
    return img


LOGO = """<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 256 256" role="img" aria-label="ARA 135 Ensino para Crianças">
<rect width="256" height="256" rx="56" fill="#0a1122"/>
<g>
<rect x="36" y="40" width="84" height="84" rx="24" fill="#38bdf8"/>
<rect x="136" y="40" width="84" height="84" rx="24" fill="#4ade80"/>
<rect x="36" y="140" width="84" height="84" rx="24" fill="#fbbf24"/>
<rect x="136" y="140" width="84" height="84" rx="24" fill="#fb7185"/>
</g>
<g font-family="sans-serif" font-size="44" font-weight="bold" fill="#081226" text-anchor="middle">
<text x="78" y="98">G</text><text x="178" y="98">F</text>
<text x="78" y="198">½</text><text x="178" y="198">V</text>
</g>
</svg>
"""


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(0).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i) for i in range(8)] + [cena(0)] * 3
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"),
                    save_all=True, append_images=quadros[1:],
                    duration=700, loop=0)
    with open(os.path.join(RAIZ, "assets", "logo.svg"), "w") as f:
        f.write(LOGO)
    print("assets gerados: logo.svg print.png demo.gif")


if __name__ == "__main__":
    main()
