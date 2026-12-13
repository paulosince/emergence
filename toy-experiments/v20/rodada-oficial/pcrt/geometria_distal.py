"""Fronteira geométrica entre proposta local e trecho fisicamente aceito.

Usa a distância contínua entre segmentos (mesma decomposição em interior
e extremidades da geometria de exploracao-local-colisao). A grade esparsa
serve apenas como filtro, jamais decide a colisão. No mesmo instante,
duas propostas incompatíveis ficam ambas bloqueadas: nenhum ID desempata.
A lei que cria propostas e a máscara anatômica não são definidas aqui.
"""
from collections import defaultdict, Counter
from dataclasses import dataclass, replace
from itertools import product
from math import dist, floor, fsum, isclose, isfinite

from conducao_distal import BocaAberta, Origem, TrechoAceito, XYZ, _xyz


def _sub(x, y):
    return tuple(a-b for a, b in zip(x, y))


def _dot(x, y):
    return fsum(a*b for a, b in zip(x, y))


def _point_segment(p, a, b):
    u, w = _sub(b, a), _sub(p, a)
    uu = _dot(u, u)
    s = min(1., max(0., _dot(u, w)/uu)) if uu else 0.
    return dist(w, tuple(s*z for z in u))


def distancia_segmentos(a, b, c, d):
    u, v, w = _sub(b, a), _sub(d, c), _sub(a, c)
    uu, uv, vv = _dot(u, u), _dot(u, v), _dot(v, v)
    # Produto vetorial evita a subtração entre normas quase idênticas.
    cruz = tuple(u[i]*v[j]-u[j]*v[i] for i,j in ((1,2),(2,0),(0,1)))
    det = _dot(cruz, cruz)
    menor = min(_point_segment(a,c,d), _point_segment(b,c,d),
                _point_segment(c,a,b), _point_segment(d,a,b))
    if det > 0:
        uw, vw = _dot(u,w), _dot(v,w)
        s, t = (uv*vw-vv*uw)/det, (uu*vw-uv*uw)/det
        if 0 < s < 1 and 0 < t < 1:
            menor = min(menor, dist(tuple(w[i]+s*u[i] for i in range(3)),
                                    tuple(t*v[i] for i in range(3))))
    return menor


@dataclass(frozen=True, slots=True)
class PropostaDistal:
    origem: Origem  # envelope do mundo; não é pista ou critério de prioridade
    anterior_mm: XYZ
    nova_mm: XYZ


class GeometriaDistal:
    def __init__(self, agenda, *, passo_max_mm, separacao_mm, dentro_do_dominio):
        if not all(isfinite(x) and x > 0 for x in (passo_max_mm, separacao_mm)):
            raise ValueError("Passo e separação exigem limites físicos positivos")
        self._agenda = agenda
        self._passo, self._sep = passo_max_mm, separacao_mm
        self._h = max(passo_max_mm, separacao_mm)
        self._dominio = dentro_do_dominio
        self._ultimo = float("-inf")
        self._pontas = {}
        self._ocupado = defaultdict(list)
        self._por_caixa = defaultdict(dict)
        self._direcao_de_saida = {}
        self._counts = Counter()

    def contagem(self):
        return dict(self._counts)

    def estado_ponta(self, origem):
        dado = self._pontas.get(origem)
        if dado is None:
            return None
        ponta, pai, _ = dado
        return ponta, (_sub(ponta, pai[1]) if pai else None)

    def direcao_de_saida(self, origem):
        return self._direcao_de_saida.get(origem)

    def vizinhas_da_ponta(self, origem, *, alcance_mm):
        """Somente deslocamentos físicos próximos, sem nome, lado ou faixa."""
        if not (isfinite(alcance_mm) and alcance_mm > 0):
            raise ValueError("Vizinhança exige alcance físico positivo")
        ponta = self._pontas[origem][0]
        return tuple(sorted(
            _sub(pos,ponta)
            for caixa in self._caixas(ponta,ponta,alcance_mm)
            for outra,pos in self._por_caixa.get(caixa,{}).items()
            if outra != origem and dist(pos,ponta) < alcance_mm))

    def _reposicionar(self, origem, ponta):
        antigo = self._pontas.get(origem)
        if antigo is not None:
            caixa = next(self._caixas(antigo[0],antigo[0]))
            del self._por_caixa[caixa][origem]
            if not self._por_caixa[caixa]:
                del self._por_caixa[caixa]
        caixa = next(self._caixas(ponta,ponta))
        self._por_caixa[caixa][origem] = ponta

    def _caixas(self, a, b, margem=0.):
        return product(*(range(floor((min(x,y)-margem)/self._h),
                               floor((max(x,y)+margem)/self._h)+1) for x,y in zip(a,b)))

    def _colide(self, k, a, b, atual, existente):
        origem, c, d, fim = existente
        if k == origem:
            # Para o próprio cabo, a vizinhança ao longo da sua linha central
            # é a mesma estrutura contínua, não um cabo independente. Recorta
            # apenas a porção antiga a menos de uma separação da ponta atual.
            excluir = self._sep - (atual-fim)
            if excluir > 0:
                tamanho = dist(c,d)
                if excluir >= tamanho:
                    return False
                d = tuple(y+(x-y)*(excluir/tamanho) for x,y in zip(c,d))
        lacuna = distancia_segmentos(a,b,c,d)
        return lacuna < self._sep and (origem != k or not isclose(lacuna, self._sep, rel_tol=1e-12))

    def resolver(self, instante):
        t = instante.tempo_s
        if t != self._agenda.agora_s or not isfinite(t) or t <= self._ultimo:
            raise ValueError("A geometria usa um único lote por instante no relógio")
        aberturas, propostas, outros = {}, {}, []
        for e in instante.internos:
            if isinstance(e, BocaAberta):
                if e.origem in aberturas or e.origem in self._pontas:
                    raise ValueError("Boca pós-Cpro duplicada")
                aberturas[e.origem] = (_xyz(e.xyz_mm), None if e.tangente_mm is None else _xyz(e.tangente_mm))
                outros.append(e)
            elif isinstance(e, PropostaDistal):
                if e.origem in propostas:
                    raise ValueError("Mais de uma proposta para a mesma ponta")
                propostas[e.origem] = (_xyz(e.anterior_mm), _xyz(e.nova_mm))
            elif isinstance(e, TrechoAceito):
                raise ValueError("Só a geometria pode aceitar um trecho nesse fluxo")
            else:
                outros.append(e)

        if any(k not in self._pontas or self._pontas[k][0] != a
               for k,(a,_) in propostas.items()):
            raise ValueError("Proposta descontínua ou sem boca de instante anterior")

        vivos = {}
        for k,(a,b) in propostas.items():
            _, pai, atual = self._pontas[k]
            passo = dist(a,b)
            if not (0 < passo <= self._passo):
                self._counts["passo_invalido"] += 1
            elif not self._dominio(a,b):
                self._counts["fora_do_dominio"] += 1
            elif (pai and (limite := min(self._sep, passo)) >
                  (lacuna := _point_segment(b, pai[1], a))
                  and not isclose(lacuna, limite, rel_tol=1e-12)):
                # Isenta a junção adjacente, não uma ponta que volta ao trecho pai.
                self._counts["reentrada_no_trecho_pai"] += 1
            elif any(self._colide(k,a,b,atual,existente)
                     for caixa in self._caixas(a,b,self._sep)
                     for existente in self._ocupado.get(caixa, ())
                     if existente is not pai):
                self._counts["colisao_com_ocupacao"] += 1
            else:
                vivos[k] = (a,b)

        concorrentes = defaultdict(list)
        bloqueados = set()
        for k,(a,b) in vivos.items():
            for caixa in self._caixas(a,b,self._sep):
                for outro,c,d in concorrentes.get(caixa, ()):
                    if distancia_segmentos(a,b,c,d) < self._sep:
                        bloqueados.update((k,outro))
            for caixa in self._caixas(a,b):
                concorrentes[caixa].append((k,a,b))

        self._counts["propostas"] += len(propostas)
        self._counts["conflito_simultaneo"] += len(bloqueados)
        for k,(pos,tangente) in aberturas.items():
            self._reposicionar(k,pos)
            self._pontas[k] = (pos,None,0.)
            self._direcao_de_saida[k] = tangente
        for k,(a,b) in vivos.items():
            if k in bloqueados:
                continue
            # O mesmo objeto em todas as caixas identifica só o trecho pai.
            fim = self._pontas[k][2] + dist(a,b)
            registro = (k,a,b,fim)
            for caixa in self._caixas(a,b):
                self._ocupado[caixa].append(registro)
            self._reposicionar(k,b)
            self._pontas[k] = (b,registro,fim)
            self._counts["trechos_aceitos"] += 1
            outros.append(TrechoAceito(k,a,b))

        self._ultimo = t
        return replace(instante, internos=tuple(outros))
