"""Ilustração (18/12/2026) da curva de estabilidade em três trechos descrita pelo Paulo.
NÃO é decisão: os passos no eixo horizontal e as inclinações são ilustrativos, escolhidos só para desenhar a forma.
Fronteiras 0,25 e 0,6: as das classes decididas em 02/12 (aqui aplicadas à estabilidade, ponto em aberto).
Cada trecho é uma Bézier cúbica definida por (x0, y0, inclinação inicial) e (x1, y1, inclinação final).
Saída: curva-estabilidade-2026-12-18.svg"""
import pathlib

TRECHOS = [  # (nome, x0, y0, m0, x1, y1, m1)
    ("Efêmera",     0,  0.00, 0.100,   4, 0.25, 0.0175),
    ("Estável",     4,  0.25, 0.0175, 24, 0.60, 0.0175),
    ("Consolidada", 24, 0.60, 0.0060, 120, 1.00, 0.0),
]

def bezier(x0, y0, m0, x1, y1, m1, n=80):
    dx = x1 - x0
    p = [(x0, y0), (x0 + dx / 3, y0 + m0 * dx / 3), (x1 - dx / 3, y1 - m1 * dx / 3), (x1, y1)]
    out = []
    for i in range(n + 1):
        t = i / n; u = 1 - t
        c = (u**3, 3*u*u*t, 3*u*t*t, t**3)
        out.append((sum(k * q[0] for k, q in zip(c, p)), sum(k * q[1] for k, q in zip(c, p))))
    return out

W, H, L, R, T, B = 900, 520, 80, 170, 40, 70
XMAX = 120
sx = lambda x: L + x / XMAX * (W - L - R)
sy = lambda y: T + (1 - y) * (H - T - B)
txt, sec, blue = "#191919", "#666666", "#257de0"
s = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" font-family="Helvetica, Arial, sans-serif">',
     f'<rect width="{W}" height="{H}" fill="#ffffff"/>']
# faixas das classes (cinzas neutros, recessivos)
for (a, b, nome, cor) in [(0, .25, "Efêmera", "#f4f4f4"), (.25, .6, "Estável", "#ebebeb"), (.6, 1, "Consolidada", "#e0e0e0")]:
    s.append(f'<rect x="{L}" y="{sy(b)}" width="{W-L-R}" height="{sy(a)-sy(b)}" fill="{cor}"/>')
for y in (.25, .6):
    s.append(f'<line x1="{L}" x2="{W-R}" y1="{sy(y)}" y2="{sy(y)}" stroke="#bdbdbd" stroke-dasharray="4 4"/>')
# eixos
s.append(f'<line x1="{L}" x2="{W-R}" y1="{sy(0)}" y2="{sy(0)}" stroke="{sec}"/>')
for y in (0, .25, .6, 1):
    s.append(f'<text x="{L-10}" y="{sy(y)+4}" text-anchor="end" font-size="13" fill="{sec}">{str(y).replace(".", ",")}</text>')
s.append(f'<text transform="translate(22,{sy(.5)}) rotate(-90)" text-anchor="middle" font-size="14" fill="{txt}">estabilidade</text>')
s.append(f'<text x="{(L+W-R)/2}" y="{H-25}" text-anchor="middle" font-size="14" fill="{txt}">'
         'passos: cada reforço espaçado sobe um passo; cada intervalo sem ser percorrida desce um (ilustrativo)</text>')
# curva
pts = []
for (_, *a) in TRECHOS:
    pts += bezier(*a)
s.append('<polyline fill="none" stroke="%s" stroke-width="2.5" points="%s"/>' % (blue, " ".join(f"{sx(x):.1f},{sy(y):.1f}" for x, y in pts)))
# rótulos das classes, à direita, com o que acontece em cada uma
rot = [(.125, "Efêmera", "reforço e decaimento rápidos"), (.425, "Estável", "quase linear"), (.8, "Consolidada", "quase não muda")]
for (y, nome, desc) in rot:
    s.append(f'<text x="{W-R+12}" y="{sy(y)-3}" font-size="14" font-weight="bold" fill="{txt}">{nome}</text>')
    s.append(f'<text x="{W-R+12}" y="{sy(y)+15}" font-size="12" fill="{sec}">{desc}</text>')
s.append(f'<text x="{L}" y="{T-15}" font-size="12" fill="{sec}">Ilustração da forma, não decisão: passos e inclinações escolhidos só para desenhar.</text>')
s.append('</svg>')
pathlib.Path(__file__).with_suffix(".svg").write_text("\n".join(s), encoding="utf-8")
# variação por passo em cada trecho (para o texto)
for (nome, x0, y0, m0, x1, y1, m1) in TRECHOS:
    print(f"{nome}: inclinação de {m0} a {m1} por passo; de {y0} a {y1} em {x1-x0} passos")
