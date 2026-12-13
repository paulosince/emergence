"""Borda V18 integral em lotes no relógio comum da V20.

Entrada: as duas pressões fornecidas pelo protocolo em Pa, na mesma base de
48 kHz. Não renderiza a sala, altera a calibração, cria Upros, agrupa por
janela ou conduz incidências. Os filtros e reservas persistem entre lotes.
As chaves físicas (lado, faixa, ponto) não identificam destinos.
"""
import numpy as np

EVENTO = np.dtype([
    ("tempo_s", "<f8"),
    ("magnitude", "<f4"),
    ("ponto", "<u2"),
    ("faixa", "u1"),
    ("lado", "u1"),
])
FS = 48_000
N_FAIXAS = 64


def _ordenar(lados):
    total = sum(len(f[0]) for lado in lados for f in lado)
    eventos = np.empty(total, dtype=EVENTO)
    i = 0
    for orelha, faixas in enumerate(lados):
        if len(faixas) != N_FAIXAS:
            raise ValueError("A borda deve fornecer todas as 64 faixas")
        for faixa, (t, p, m) in enumerate(faixas):
            n = len(t)
            if (len(p) != n or len(m) != n or np.any(~np.isfinite(t))
                    or np.any(~np.isfinite(m)) or np.any(m < 0)
                    or p.dtype.kind not in "iu" or np.any(p < 0) or np.any(p > 65535)):
                raise ValueError(f"Incidências inválidas em lado {orelha}, faixa {faixa}")
            janela = eventos[i:i+n]
            for nome, valor in zip(EVENTO.names, (t, m, p, faixa, orelha)):
                janela[nome] = valor
            i += n
    return eventos[np.argsort(eventos["tempo_s"], kind="stable")]


def _lotes_coerentes(lotes):
    """Não dividir empates entre entregas, inclusive na fronteira de bloco.

    A ordem por faixa/lado dentro do empate vem da disposição da memória,
    não é prioridade da PCRT. O consumidor deve processar o instante inteiro.
    """
    pendente = np.empty(0, dtype=EVENTO)
    for lote in lotes:
        if not len(lote):
            continue
        if len(pendente) and lote["tempo_s"][0] < pendente["tempo_s"][-1]:
            raise RuntimeError("Os lotes da borda inverteram a ordem do relógio")
        if len(pendente):
            lote = np.concatenate((pendente, lote))
        ts = lote["tempo_s"]
        corte = int(np.searchsorted(ts, ts[-1], side="left"))
        if corte:
            yield lote[:corte]
        pendente = lote[corte:].copy()
    if len(pendente):
        yield pendente


def instantes(lote):
    """Vistas de grupos simultâneos, sem aproximar timestamps distintos."""
    t = lote["tempo_s"]
    if len(t):
        inicio = 0
        for fim in np.flatnonzero(t[:-1] != t[1:]) + 1:
            yield lote[inicio:fim]
            inicio = fim
        yield lote[inicio:]


def fluxo_binaural(mic_pa, *, taxa_hz, pontos, parametros,
                   bloco_amostras=2*FS, cap_por_faixa=1_200_000):
    """Itera os eventos nativos sem guardar uma gravação inteira de pulsos.

    Use os mesmos limites de bloco do protocolo transdutivo de referência
    para igualdade bit a bit dos timestamps, inclusive na aritmética float64.
    Se a Borda exceder a capacidade, levanta erro em vez de emitir lote cortado.
    """
    from coclea import CocleaContinua, atenuacao_reflexo
    from cena import nivel_reflexo
    from motor import Borda

    mic_pa = np.asarray(mic_pa, dtype=np.float64)
    if (taxa_hz != FS or mic_pa.ndim != 2 or mic_pa.shape[0] != 2
            or not mic_pa.shape[1] or not np.isfinite(mic_pa).all()):
        raise ValueError("Forneça dois microfones em Pa a 48 kHz, no mesmo relógio")
    if (not isinstance(bloco_amostras, int) or bloco_amostras <= 0
            or not isinstance(cap_por_faixa, int) or cap_por_faixa <= 0):
        raise ValueError("O tamanho do bloco e a capacidade devem ser inteiros positivos")
    if len(pontos) != N_FAIXAS:
        raise ValueError("São necessárias as 64 faixas da borda, sem amostragem")

    filtros = [CocleaContinua() for _ in range(2)]
    bordas = [Borda(pontos, parametros) for _ in range(2)]
    reflexos = [nivel_reflexo({"local": canal}) for canal in mic_pa]

    def transduzir():
        for inicio in range(0, mic_pa.shape[1], bloco_amostras):
            sl = slice(inicio, inicio + bloco_amostras)
            lados = []
            for lado in range(2):
                d = filtros[lado].processar(
                    mic_pa[lado, sl], atenuacao_reflexo(reflexos[lado][sl]))
                lados.append(bordas[lado].rodar(d, inicio / FS, cap=cap_por_faixa))
            yield _ordenar(lados)

    yield from _lotes_coerentes(transduzir())
