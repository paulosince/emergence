"""Rodada 5 da extensão (correção 07, glia): previsões G1–G4 do pré-registro (preregistro-extensao-rodada5-glia.md) e as
séries por janela de 10 s de som. Só leitura. Uso: python3 ext5.py [prefixo=ext5] [ref=ext3] → analise/dados/ext-<prefixo>-G.json

- G1: Uints fora do registro (pelo estado salvo final, se existir; senão marcado como indisponível) e o contador de fracassos
  de Uint fora da lista;
- G2: Ustr novas na Volumétrica encurtada e quantas fora da caixa da grade inicial;
- G3: por janela de 10 s dentro de cada apresentação, criação de Uints (log_u), estouros (início de cadeia em log_g) e criação
  de Ustr (log_g); compara a média por janela da 2ª e da 5ª apresentação; G3d = teto nunca acionado;
- G4: estouros sem Ustr = 0 e Ustr nova sem lugar livre = 0;
- interpretação: reutilização (Previsão 1, passagens por ramos antigos) contra a rodada 3, por apresentação."""
import sys, json, pickle, pathlib
import numpy as np

D = pathlib.Path(__file__).resolve().parents[1] / "motor" / "dados"; OUT = pathlib.Path(__file__).resolve().parent / "dados"
PRE = sys.argv[1] if len(sys.argv) > 1 else "ext5"
REF = sys.argv[2] if len(sys.argv) > 2 else "ext3"
BR = ["faixa790", "faixa263", "compacta263", "compacta790"]   # as ausentes num prefixo são puladas
NOME = {"faixa790": "Planar", "faixa263": "Planar encurtada", "compacta263": "Volumétrica encurtada", "compacta790": "Volumétrica não encurtada"}
JAN = 10.0
K = lambda res, k: [int(x["contadores"].get(k, 0)) for x in res]


def janelas(t, res):
    """Contagem por janela de 10 s em cada apresentação (instantes absolutos do motor)."""
    out = []
    for ap in res:
        t0, dur = ap["inicio"], ap["dur"]
        nj = max(1, int(np.ceil(dur / JAN)))
        h = np.histogram(t, bins=np.linspace(t0, t0 + nj * JAN, nj + 1))[0]
        out.append(h.tolist())
    return out


def reuso(pre):
    f = D / f"{pre}-medidas.json"
    if not f.exists():
        return None
    d = json.loads(f.read_text())
    return {b["braco"]: [p["por_ramos_antigos"] for p in b["passagens"]] for b in d["bracos"]}


R = {}; RU, RU_REF = reuso(PRE), reuso(REF)
for b in BR:
    f = D / f"{PRE}-{b}-esq.npz"
    if not f.exists():
        continue
    z = np.load(f); res = json.loads(str(z["resumo"])); N = int(z["N"]); nu0 = int(z["nu0"])
    lg = z["log_g"]; lu = z["log_u"]
    r = dict(nome=NOME[b])
    # G1
    ck = D / f"{PRE}-{b}-estado-esq.pkl"
    fora = None
    if ck.exists():
        st = pickle.load(open(ck, "rb")); ne = st["ne"]; mem, nmem = st["mem"], st["nmem"]
        na = np.zeros(ne - N, bool)
        for U in range(len(nmem)):
            for s_ in range(nmem[U]):
                e = mem[U, s_]
                if e >= N:
                    na[e - N] = True
        fora = int((~na).sum()); del st
    r["G1"] = dict(uints_fora_do_registro=fora, fracassos_fora_da_lista=sum(K(res, "fracassos de Uint fora da lista do território")),
                   confirma=(fora == 0 if fora is not None else None) and sum(K(res, "fracassos de Uint fora da lista do território")) == 0)
    # G2 (só na Volumétrica encurtada)
    ux, uy, uz = z["ux"], z["uy"], z["uz"]
    caixa = lambda x, y, zz: (x < ux[:nu0].min()) | (x > ux[:nu0].max()) | (y < uy[:nu0].min()) | (y > uy[:nu0].max()) | (zz < uz[:nu0].min()) | (zz > uz[:nu0].max())
    fora_caixa = int(caixa(lg[:, 1], lg[:, 2], lg[:, 3]).sum()) if len(lg) else 0
    r["G2"] = dict(ustr_novas=int(len(lg)), fora_da_caixa_inicial=fora_caixa, confirma=(len(lg) > 0 and fora_caixa > 0) if b == "compacta263" else None)
    # G3
    ju = janelas(lu[:, 0], res)
    je = janelas(lg[lg[:, 6] == 1, 0], res) if len(lg) else [[0] for _ in res]
    jg = janelas(lg[:, 0], res) if len(lg) else [[0] for _ in res]
    m = lambda j, a: float(np.mean(j[a]))
    teto = sum(K(res, "teto de Ustr acionado (correção 07)"))
    r["G3"] = dict(janela_s=JAN, uints_por_janela=ju, estouros_por_janela=je, ustr_por_janela=jg,
                   G3a=dict(ap2=m(ju, 1), ap5=m(ju, 4), cai=m(ju, 4) < m(ju, 1)),
                   G3b=dict(ap2=m(je, 1), ap5=m(je, 4), cai=m(je, 4) < m(je, 1)),
                   G3c=dict(ap2=m(jg, 1), ap5=m(jg, 4), cai=m(jg, 4) < m(jg, 1)),
                   G3d=dict(teto_acionado=teto, confirma=teto == 0))
    # G4
    sem = sum(K(res, "estouros: sem Ustr (correção 07)")); semlugar = sum(K(res, "Ustr nova sem lugar livre (correção 07)"))
    r["G4"] = dict(estouros_sem_ustr=sem, ustr_sem_lugar=semlugar, confirma=sem == 0 and semlugar == 0)
    # contexto
    r["estouros_por_motivo"] = dict(sem_ustr=sem, fora_do_alcance=sum(K(res, "estouros: fora do alcance (correção 07)")),
                                    registro_cheio=sum(K(res, "estouros: registro cheio (correção 07)")))
    r["ustr_por_apresentacao"] = [x.get("ustr") for x in res]
    r["uints_por_apresentacao"] = [x["uints"] for x in res]
    r["disparos_por_apresentacao"] = K(res, "disparos de Uint")
    r["fracoes_06"] = dict(buscas_sem_centro_livre=sum(K(res, "buscas sem centro de cubo livre (correção 06)")),
                           uints_com_fracao=sum(K(res, "Uints em posição com fração (correção 06)")))
    if RU and RU_REF and b in RU and b in RU_REF:
        dif = [a - c for a, c in zip(RU[b], RU_REF[b])]
        r["reuso_previsao1"] = dict(rodada=RU[b], referencia=RU_REF[b], diferenca_pp=dif, cai_mais_de_1pp=any(x < -0.01 for x in dif[1:]))   # frações 0–1: 1 ponto percentual = 0,01
    R[b] = r
OUT.mkdir(exist_ok=True)
(OUT / f"ext-{PRE}-G.json").write_text(json.dumps(R, ensure_ascii=False, indent=1))
print("gravado", OUT / f"ext-{PRE}-G.json", "configurações:", list(R))
