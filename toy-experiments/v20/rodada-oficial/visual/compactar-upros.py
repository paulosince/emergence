"""Cria faixas de replay, sem alterar o UPRO auditado nem a contagem de unidades.

A aproximação é exclusivamente visual. Seleciona amostras reais e interpola
em tempo, não por distância. Agrupamento: (lado, faixa auditada, ponto).
"""
import argparse
import gzip
import hashlib
import json
import math
import shutil
import struct
import tempfile
from pathlib import Path

import numpy as np
from numba import njit

EVENTO = np.dtype([("x", "<f8"), ("y", "<f8"), ("z", "<f8"), ("t", "<f8"),
                   ("u", "<u4"), ("prev", "<u4")])


@njit(cache=True)
def reagrupar(eventos, cursor, pontos):
    for e in eventos:
        u = e["u"]
        i = cursor[u]
        cursor[u] += 1
        pontos[i, 0] = e["x"]
        pontos[i, 1] = e["y"]
        pontos[i, 2] = e["z"]
        pontos[i, 3] = e["t"]


@njit(cache=True)
def amostras(p, tolerancia):
    """Retém início/fim e limita o erro no mesmo instante em todo segmento."""
    n = len(p)
    manter = np.zeros(n, np.bool_)
    if not n:
        return manter
    manter[0] = manter[n-1] = True
    pilha = [(0, n - 1)]
    while pilha:
        a, b = pilha.pop()
        if b - a < 2:
            continue
        maior, k = tolerancia * tolerancia, 0
        dt = p[b, 3] - p[a, 3]
        for i in range(a + 1, b):
            f = (p[i, 3] - p[a, 3]) / dt
            erro = 0.
            for c in range(3):
                d = p[i, c] - (p[a, c] + f * (p[b, c] - p[a, c]))
                erro += d*d
            if erro > maior:
                maior, k = erro, i
        if k != 0:
            manter[k] = True
            pilha.append((a, k))
            pilha.append((k, b))
    return manter


def sha(arquivo):
    with arquivo.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def compactar(prefixo, pasta, tolerancia=4.0):
    if not math.isfinite(tolerancia) or tolerancia <= 0:
        raise ValueError("Tolerância visual deve ser positiva")
    meta = json.loads(Path(str(prefixo) + ".json").read_text())
    val = json.loads(Path(str(prefixo) + ".validado.json").read_text())
    m, rows = meta["metrics"], meta["rows"]
    n, lado = m["pontos_registrados"], m["ear"]
    if lado not in (0, 1) or m["ear_x_direction"] != 1 - 2*lado:
        raise ValueError("Lado inválido")
    if (m["limit"] != "boca da Cpro" or m["pares_com_penetracao"] or
        val["penetracoes"] or n != val["pontos"] or len(m["bands"]) != 64 or
        sum(r["last"] >= 0 for r in rows) != val["nascidas"] or
        sum("passou" in r for r in rows) != val["saidas"] or len(rows) != val["alistadas"]):
        raise ValueError("O replay exige um registro íntegro e auditado")
    bruto = Path(str(prefixo) + ".upro.gz")
    pasta.mkdir(parents=True, exist_ok=True)
    arquivos = []
    with tempfile.TemporaryDirectory(dir=pasta) as td:
        td = Path(td)
        with gzip.open(bruto, "rb") as entrada, (td / "raw").open("wb") as raw:
            if entrada.read(16) != struct.pack("<4sIQ", b"UPRO", 1, n):
                raise ValueError("Cabeçalho do registro UPRO divergente")
            shutil.copyfileobj(entrada, raw, 8 << 20)
        if (td / "raw").stat().st_size != n*EVENTO.itemsize:
            raise ValueError("Tamanho UPRO divergente")
        eventos = np.memmap(td / "raw", dtype=EVENTO, mode="r", shape=(n,)) if n else np.empty(0, dtype=EVENTO)
        contagens = np.zeros(len(rows), np.int64)
        for i in range(0, n, 1 << 20):
            dono = eventos["u"][i:i + (1 << 20)]
            if np.any(dono >= len(rows)):
                raise ValueError("Ponto UPRO sem origem")
            contagens += np.bincount(dono, minlength=len(rows))
        if np.any((contagens > 0) != np.array([r["last"] >= 0 for r in rows], dtype=bool)):
            raise ValueError("Uma origem auditada foi alterada")
        inicio = np.r_[np.int64(0), np.cumsum(contagens)]
        pontos = np.memmap(td / "pontos", dtype=np.float64, mode="w+", shape=(n, 4)) if n else np.empty((0, 4))
        cursor = inicio[:-1].copy()
        if n:
            reagrupar(eventos, cursor, pontos)
        for primeira in range(0, 64, 8):
            ids = sorted((i for i, r in enumerate(rows)
                          if primeira <= r["band"] < primeira + 8 and contagens[i]),
                         key=lambda i: (rows[i]["band"], rows[i]["id"]))
            arquivo = pasta / f"upros-{lado}-{primeira:02}.bin.gz"
            amostradas = 0
            with arquivo.open("wb") as f, gzip.GzipFile(filename="", mode="wb", fileobj=f, mtime=0) as out:
                out.write(struct.pack("<4sIII", b"UVIS", 1, lado, len(ids)))
                for i in ids:
                    r = rows[i]
                    trilha = pontos[inicio[i]:inicio[i+1]]
                    if float(trilha[0, 3]) != r["b"] or ("passou" in r and float(trilha[-1, 3]) != r["passou"]):
                        raise ValueError("Relógio de nascimento/saída divergente")
                    amostra = trilha[amostras(trilha, tolerancia)].astype("<f4")
                    if len(amostra) > 1 and np.any(np.diff(amostra[:, 3]) <= 0):
                        raise ValueError("A precisão visual não distingue os instantes")
                    amostradas += len(amostra)
                    out.write(struct.pack("<HHII", r["band"], r["id"], int("passou" in r), len(amostra)))
                    out.write(amostra.tobytes())
            arquivos.append(dict(url=arquivo.name, faixa_inicial=primeira, upros=len(ids),
                                 amostras=amostradas, bytes=arquivo.stat().st_size, sha256=sha(arquivo)))
    if sum(a["upros"] for a in arquivos) != val["nascidas"]:
        raise ValueError("As origens do replay divergiram da auditoria")
    return dict(lado=lado, referencia_mm=m["reference_mm"], direcao=m["ear_x_direction"],
                auditoria=val, faixas=m["bands"], fonte_sha256=sha(bruto),
                proveniencia=meta.get("proveniencia"), arquivos=arquivos)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("esquerda", type=Path, help="prefixo do UPRO/JSON da esquerda")
    p.add_argument("direita", type=Path, help="prefixo do UPRO/JSON da direita")
    p.add_argument("pasta", type=Path)
    p.add_argument("--tolerancia-visual-um", type=float, default=4.)
    a = p.parse_args()
    lados = [compactar(b, a.pasta, a.tolerancia_visual_um) for b in (a.esquerda, a.direita)]
    if [x["lado"] for x in lados] != [0, 1] or not lados[0]["proveniencia"] or lados[0]["proveniencia"] != lados[1]["proveniencia"]:
        raise ValueError("Os UPROs não são das duas cócleas do mesmo registro")
    manifest = dict(schema="emergence.v20.upros-visual.v1",
                    tolerancia_interpolacao_um=a.tolerancia_visual_um,
                    quantizacao="float32 (µm, s)", lados=lados)
    (a.pasta / "manifesto.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")
