#!/usr/bin/env python3
"""Print + demo.gif do ARA 947: véu de renda sobre a multidão de silhuetas."""
import os
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
SERIF = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
SANS = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
MONO = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"


def fonte(caminho, tamanho):
    return ImageFont.truetype(caminho, tamanho)


def cena(w, h, veu=1.0):
    img = Image.new("RGB", (w, h), (246, 239, 227))
    d = ImageDraw.Draw(img)
    d.text((50, 44), "O Véu sobre a Multidão", font=fonte(SERIF, 38), fill=(74, 63, 53))
    d.text((50, 92), "ARA 947 · Privacidade Diferencial · simulação rotulada",
           font=fonte(SANS, 18), fill=(138, 122, 104))
    x0, y0, x1, y1 = 60, 140, w - 60, h - 150
    d.rectangle([x0, y0, x1, y1], fill=(239, 228, 208), outline=(176, 154, 125), width=3)
    colunas, linhas = 10, 4
    for i in range(40):
        cx = x0 + 70 + (i % colunas) * (x1 - x0 - 140) // (colunas - 1)
        cy = y0 + 62 + (i // colunas) * (y1 - y0 - 110) // (linhas - 1)
        destaque = i == 0
        d.ellipse([cx - 17, cy - 17, cx + 17, cy + 17],
                  fill=(163, 59, 59) if destaque else (93, 80, 68))
        d.pieslice([cx - 28, cy + 8, cx + 28, cy + 62], 180, 360,
                   fill=(192, 90, 90) if destaque else (122, 106, 88))
    if veu > 0:
        camada = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        dv = ImageDraw.Draw(camada)
        alpha = int(165 * veu)
        dv.rectangle([x0, y0, x1, y1], fill=(250, 244, 230, alpha))
        for y in range(y0 + 12, y1, 26):
            for x in range(x0 + 12, x1, 26):
                dv.ellipse([x - 4, y - 4, x + 4, y + 4], fill=(255, 252, 244, min(255, alpha + 60)))
        img = Image.alpha_composite(img.convert("RGBA"), camada).convert("RGB")
        d = ImageDraw.Draw(img)
    rotulo = "véu baixado — só o agregado com ruído sai daqui" if veu > 0.5 \
        else "véu levantado — a pessoa em vermelho quase não move a média"
    d.rectangle([w // 2 - 380, h - 104, w // 2 + 380, h - 52], fill=(255, 252, 244), outline=(176, 154, 125))
    d.text((w // 2, h - 78), rotulo, font=fonte(MONO, 16), fill=(74, 63, 53), anchor="mm")
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(1200, 760, veu=1.0).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(900, 570, veu=v) for v in (1.0, 0.65, 0.3, 0.0, 0.0, 0.65)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=650, loop=0)
    print("assets/print.png e assets/demo.gif gerados")


if __name__ == "__main__":
    main()
