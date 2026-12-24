"""Ilustração (18/12/2026): classes de consolidação (confiança × estabilidade) no plano confiança × estabilidade,
com as fronteiras propostas pelo Paulo em 18/12 (efêmera < 0,2 <= estável < 0,8 <= consolidada), ainda não decididas.
Saída: classes-confianca-estabilidade-2026-12-18.svg"""
import pathlib
W, H, L, R, T, B = 760, 640, 90, 200, 50, 80
S = W - L - R
sx = lambda c: L + c * S
sy = lambda s: T + (1 - s) * (H - T - B)
txt, sec = "#191919", "#666666"
def regiao(lo, hi, cor):
    pts = []
    n = 200
    # área entre as curvas c*s = lo e c*s = hi, dentro do quadrado
    up = [(i / n, min(1.0, hi / max(i / n, 1e-9))) for i in range(n + 1)]
    dn = [(i / n, min(1.0, lo / max(i / n, 1e-9))) for i in range(n + 1)]
    for c, s in up: pts.append(f"{sx(c):.1f},{sy(s):.1f}")
    for c, s in reversed(dn): pts.append(f"{sx(c):.1f},{sy(s):.1f}")
    return f'<polygon points="{" ".join(pts)}" fill="{cor}"/>'
o = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" font-family="Helvetica, Arial, sans-serif">',
     f'<rect width="{W}" height="{H}" fill="#fff"/>',
     regiao(0.0, 0.2, "#f2f2f2"), regiao(0.2, 0.8, "#dfe9f7"), regiao(0.8, 1.0001, "#84b9f3")]
for k in (0.2, 0.8):
    pts = " ".join(f"{sx(c):.1f},{sy(k/c):.1f}" for c in [k + i * (1 - k) / 200 for i in range(201)])
    o.append(f'<polyline points="{pts}" fill="none" stroke="#1757ac" stroke-width="2"/>')
o.append(f'<rect x="{L}" y="{T}" width="{S}" height="{H-T-B}" fill="none" stroke="{sec}"/>')
for v in (0, .2, .4, .5, .6, .8, 1):
    lab = str(v).replace(".", ",")
    o.append(f'<text x="{sx(v)}" y="{H-B+20}" text-anchor="middle" font-size="12" fill="{sec}">{lab}</text>')
    o.append(f'<text x="{L-8}" y="{sy(v)+4}" text-anchor="end" font-size="12" fill="{sec}">{lab}</text>')
o.append(f'<text x="{L+S/2}" y="{H-B+48}" text-anchor="middle" font-size="14" fill="{txt}">confiança</text>')
o.append(f'<text transform="translate(28,{sy(.5)}) rotate(-90)" text-anchor="middle" font-size="14" fill="{txt}">estabilidade</text>')
for (y, n, d) in [(.1, "Efêmera", "consolidação &lt; 0,2"), (.5, "Estável", "0,2 a 0,8"), (.93, "Consolidada", "≥ 0,8: as duas altas")]:
    o.append(f'<text x="{W-R+14}" y="{sy(y)-2}" font-size="14" font-weight="bold" fill="{txt}">{n}</text>')
    o.append(f'<text x="{W-R+14}" y="{sy(y)+15}" font-size="12" fill="{sec}">{d}</text>')
# pontos de exemplo
for (c, s, r) in [(0.5, 0.1, "A"), (0.5, 0.4, "B"), (0.5, 1.0, "C"), (0.9, 0.9, "D")]:
    o.append(f'<circle cx="{sx(c)}" cy="{sy(s)}" r="5" fill="{txt}" stroke="#fff" stroke-width="2"/>')
    o.append(f'<text x="{sx(c)+9}" y="{sy(s)+4}" font-size="13" font-weight="bold" fill="{txt}">{r}</text>')
o.append(f'<text x="{L}" y="{T-18}" font-size="12" fill="{sec}">Fronteiras 0,2 e 0,8 propostas em 18/12 (não decididas). Consolidação = confiança × estabilidade.</text>')
o.append("</svg>")
pathlib.Path(__file__).with_suffix(".svg").write_text("\n".join(o), encoding="utf-8")
