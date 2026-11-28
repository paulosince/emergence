"""V0.19 — incidências do ouvido E por banda em cada gravação (a entrada do motor no modo contínuo), para classificar as bandas
em comuns e exclusivas (pré-registro da rodada principal, seção 5.1). Não depende do resultado do motor: é a entrada.

Uso: python contar_bandas.py <dur> <gravação> [<gravação> ...]  ->  dados/bandas-incidencias.json
A borda é a mesma do executor (teste_c.py): entrada contínua calculada à parte, cóclea contínua, pedaços de 5 s."""
import sys, json, pathlib
import numpy as np
import teste_c as tc


def main(dur, gravs):
    P = tc.pontos.construir(); par = json.loads((tc.V18 / "calibracao.json").read_text())["parametros"]; out = {}
    for g in gravs:
        g = pathlib.Path(g).resolve(); d = min(tc.duracao(g), dur)
        mic, niv = tc.entrada_continua(g, d); CC = tc.coclea.CocleaContinua(); B = tc.m18.Borda(P, par)
        cnt = np.zeros(64, np.int64); ini = 0.0
        while ini < d - 1e-6:
            fim = min(ini + 5.0, d); i0, i1 = int(round(ini * tc.cena.FS)), min(int(round(fim * tc.cena.FS)), len(niv))
            D = CC.processar(mic["esq"][i0:i1], reflexo_db=tc.coclea.atenuacao_reflexo(niv[i0:i1]))
            for b, e in enumerate(B.rodar(D, ini, cap=3_000_000)): cnt[b] += len(e[0])
            ini = fim
        out[g.stem] = dict(dur=d, incidencias=cnt.tolist()); print(g.stem, int(cnt.sum()), flush=True)
    (tc.DADOS / "bandas-incidencias.json").write_text(json.dumps(out, indent=1))


if __name__ == "__main__":
    main(float(sys.argv[1]), sys.argv[2:])
