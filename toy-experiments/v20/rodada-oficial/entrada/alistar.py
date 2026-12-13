"""Alistamento da V20: uma candidata por primeira incidência positiva, sem amostra."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import sys

import numpy as np
from fluxo_binaural import EVENTO, FS, N_FAIXAS, fluxo_binaural

SCHEMA = "emergence.v20.alistamento-integral.v1"


def alistar(lotes, capacidade):
    cap = np.asarray(capacidade, dtype=np.int64)
    if cap.shape != (N_FAIXAS,) or np.any(cap <= 0):
        raise ValueError("Faltam as capacidades das 64 faixas")
    offset = np.r_[0, np.cumsum(cap)]
    total = int(offset[-1])
    primeira = np.full(total * 2, np.nan)
    magnitude = np.zeros(total * 2, dtype=np.float32)
    ocorrencias = np.zeros(total * 2, dtype=np.int64)
    ultimo = -np.inf
    for lote in lotes:
        if lote.dtype != EVENTO:
            raise ValueError("Aceita apenas incidências nativas com relógio explícito")
        if not len(lote):
            continue
        t = lote["tempo_s"]
        if t[0] <= ultimo or t[0] < 0 or not np.isfinite(t).all() or np.any(t[:-1] > t[1:]):
            raise ValueError("Lote fora do relógio ou instante dividido")
        ultimo = float(t[-1])
        faixas, lados, pts, ms = (lote[x] for x in ("faixa","lado","ponto","magnitude"))
        if (np.any(faixas >= N_FAIXAS) or np.any(lados > 1)
                or np.any(pts >= cap[faixas]) or not np.isfinite(ms).all() or np.any(ms < 0)):
            raise ValueError("Incidência fora da geometria transdutiva")
        ativo = ms > 0
        k = lados[ativo].astype(np.int64)*total + offset[faixas[ativo]] + pts[ativo]
        ocorrencias += np.bincount(k, minlength=2*total)
        novo = np.flatnonzero(np.isnan(primeira[k]))
        ids, i0 = np.unique(k[novo], return_index=True)
        ix = novo[i0]
        primeira[ids] = t[ativo][ix]
        magnitude[ids] = ms[ativo][ix]
    origens, auditoria = [], []
    for lado in range(2):
        linhas, por_faixa, totais = [], [], []
        for band in range(N_FAIXAS):
            base = total*lado + offset[band]
            ativos = np.flatnonzero(ocorrencias[base:base+cap[band]] > 0)
            src = base + ativos
            por_faixa.append(len(src))
            totais.append(int(ocorrencias[src].sum()))
            linhas.extend((band, int(p), float(primeira[i]), float(magnitude[i]), int(ocorrencias[i]))
                          for p,i in zip(ativos,src))
        origens.append(linhas)
        auditoria.append(dict(pontos_ativos_por_faixa=por_faixa,incidencias_por_faixa=totais,
                              pontos_ativos=len(linhas),incidencias_totais=sum(totais)))
    return origens, auditoria


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("borda", type=Path)
    ap.add_argument("mic_pa_npy", type=Path, help="Matriz (E/D, amostras), pressão calibrada em Pa, float64")
    ap.add_argument("saida", type=Path)
    ap.add_argument("--taxa", type=int, required=True)
    args = ap.parse_args()
    sys.path.insert(0, str(args.borda.resolve()))
    from pontos import construir

    mic = np.load(args.mic_pa_npy, allow_pickle=False)
    if mic.dtype != np.dtype("<f8") or mic.ndim!=2 or mic.shape[0]!=2:
        raise ValueError("Forneça a pressão física float64 dos dois microfones, não MP3/PCM normalizado")
    calib = (args.borda/"calibracao.json").read_bytes()
    ps = construir()
    cap = [len(p["limiar_db"]) for p in ps]
    if len(cap)!=64 or sum(cap)!=21731:
        raise ValueError("Capacidade não corresponde às Utrds do atlas V18")
    lotes = fluxo_binaural(mic,taxa_hz=args.taxa,pontos=ps,parametros=json.loads(calib)["parametros"])
    origens, audit = alistar(lotes, cap)
    sha = lambda x:hashlib.sha256(x).hexdigest()
    meta = dict(schema=SCHEMA, taxa_hz=FS,audio_s=mic.shape[1]/FS,
        mic_sha256=[sha(v.tobytes()) for v in mic],
        borda_sha256={p:sha((args.borda/p).read_bytes()) for p in
                      ("calibracao.json","motor.py","cena.py","coclea.py","pontos.py")},
        colunas=["faixa","posicao","primeira_incidencia_s","magnitude_primeira_incidencia","total_incidencias_positivas"],
        capacidade_por_faixa=cap,origens=origens,audit=audit)
    saida=args.saida
    with saida.open("xb") as arquivo:
        with gzip.GzipFile(filename="",mode="wb",fileobj=arquivo,mtime=0) as gz:
            gz.write(json.dumps(meta,separators=(",",":"),allow_nan=False).encode())
    print(json.dumps(audit))


if __name__=="__main__":
    main()
