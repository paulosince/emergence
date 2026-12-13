"""Verificações do adaptador, não experimento de formação."""
import json
import sys
from pathlib import Path
import numpy as np
from fluxo_binaural import EVENTO, FS, _lotes_coerentes, fluxo_binaural, instantes

B = Path(sys.argv[1])
sys.path.insert(0, str(B))
import cena
import coclea
import motor
import pontos

def verificar_fronteira():
    e = np.array([(1., .5, 7, 0, 0), (2., .5, 4, 1, 0)], dtype=EVENTO)
    d = np.array([(2., .5, 0, 0, 1), (3., .5, 8, 1, 1)], dtype=EVENTO)
    lotes = list(_lotes_coerentes([e, np.empty(0, dtype=EVENTO), d]))
    assert [g.size for lote in lotes for g in instantes(lote)] == [1, 2, 1]
    assert np.array_equal(np.concatenate(lotes), np.r_[e, d])
    try:
        list(_lotes_coerentes([d, e]))
    except RuntimeError:
        pass
    else:
        raise AssertionError("lote fora de relógio aceito")

def verificar_borda():
    # Som de aferição curto da interface, não arquivos oficiais.
    t = np.arange(FS // 10) / FS
    mic = np.stack([.7 * np.sin(2*np.pi*731*t), .3 * np.sin(2*np.pi*1480*t)])
    par = json.loads((B / "calibracao.json").read_text())["parametros"]
    ps = pontos.construir()
    assert sum(len(b["limiar_db"]) for b in ps) == 21731
    bloco, cap = 1200, 20_000
    lotes = list(fluxo_binaural(mic, taxa_hz=FS, pontos=ps, parametros=par,
                               bloco_amostras=bloco, cap_por_faixa=cap))
    assert lotes and all(a["tempo_s"][-1] < b["tempo_s"][0] for a,b in zip(lotes,lotes[1:]))
    total = np.concatenate(lotes)
    for lado, canal in enumerate(mic):
        cb = coclea.CocleaContinua()
        bo = motor.Borda(ps, par)
        refl = cena.nivel_reflexo({"local": canal})
        base = [bo.rodar(cb.processar(canal[i:i+bloco],
                       coclea.atenuacao_reflexo(refl[i:i+bloco])), i / FS, cap=cap)
                for i in range(0, len(canal), bloco)]
        for f in range(64):
            want = [np.concatenate([rodada[f][k] for rodada in base]) for k in range(3)]
            got = total[(total["lado"] == lado) & (total["faixa"] == f)]
            idx = np.argsort(want[0], kind="stable")
            for key, arr in zip(("tempo_s","ponto","magnitude"), want):
                assert np.array_equal(got[key], arr[idx]), (lado,f,key)
    print(f"{len(total)} eventos idênticos à borda direta, 64 faixas × 2 lados")

verificar_fronteira()
verificar_borda()
