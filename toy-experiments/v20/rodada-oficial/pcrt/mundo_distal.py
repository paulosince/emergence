"""Montagem do relógio local: geometria → condução → campos → ponta.

A regra de crescimento recebe somente estado físico local. Este laço
não cria oportunidade ou programa constitutivo por conta própria:
a fonte deve agendar cada oportunidade com o suporte que de fato chegou.
"""
from collections import Counter
from dataclasses import dataclass
from math import dist, isfinite

from conducao_distal import Origem, XYZ, _xyz
from geometria_distal import PropostaDistal


@dataclass(frozen=True, slots=True)
class OportunidadeCrescimento:
    origem: Origem  # localiza a ponta no mundo; não passa para a regra
    suporte: float


@dataclass(frozen=True, slots=True)
class EstadoLocal:
    ponta_mm: XYZ
    avancou_mm: XYZ | None
    suporte: float


@dataclass(frozen=True, slots=True)
class IntencaoDistal:
    """Deslocamento a tentar e duração de crescimento, sem endereço."""
    deslocamento_mm: XYZ
    duracao_s: float


class MundoDistal:
    def __init__(self, agenda, geometria, condutor, pos_cpro, *, politica_local,
                 raio_sondagem_mm, ler_retorno):
        if not (isfinite(raio_sondagem_mm) and raio_sondagem_mm > 0):
            raise ValueError("Raio sensorial da ponta deve ser explícito")
        self._agenda, self._g, self._c, self._pos = agenda, geometria, condutor, pos_cpro
        self._politica, self._raio, self._ler = politica_local, raio_sondagem_mm, ler_retorno
        self._pendentes = {}
        self._contagem = Counter()

    def contagem(self):
        return dict(self._contagem) | {"propostas_pendentes":len(self._pendentes)}

    def _propor(self, instante):
        suporte = {}
        for e in instante.internos:
            if isinstance(e, PropostaDistal):
                if self._pendentes.pop(e.origem, None) != instante.tempo_s:
                    raise ValueError("Proposta distal não originada da decisão local")
            if isinstance(e, OportunidadeCrescimento):
                if e.origem in suporte:
                    raise ValueError("Entregar em uma única oportunidade o suporte simultâneo da ponta")
                if not (isfinite(e.suporte) and e.suporte > 0):
                    raise ValueError("Oportunidade exige suporte físico positivo")
                suporte[e.origem] = e.suporte
        return suporte

    def _sonda_local(self, ponta, tempo):
        def sondar(deslocamento):
            if self._agenda.agora_s != tempo:
                raise ValueError("A sondagem pertence ao instante da decisão local")
            delta = _xyz(deslocamento)
            if dist(delta, (0.,0.,0.)) > self._raio:
                raise ValueError("Sondagem ultrapassa a vizinhança física da ponta")
            return self._ler(tuple(x+y for x,y in zip(ponta,delta)))
        return sondar

    def passo(self, *, ate_s=float("inf")):
        instante = self._agenda.proximo(ate_s=ate_s)
        if instante is None:
            return None
        suporte = self._propor(instante)
        lote = self._g.resolver(instante)
        obs = self._pos.resolver(lote, resolver_pontas=self._c.resolver_pontas)
        for origem, dose in sorted(suporte.items()):
            self._contagem["oportunidades"] += 1
            dados = self._g.estado_ponta(origem)
            if dados is None:
                self._contagem["sem_ponta"] += 1
                continue
            if origem in self._pendentes:
                self._contagem["crescimento_em_andamento"] += 1
                continue
            ponta, heading = dados

            sondar = self._sonda_local(ponta, instante.tempo_s)
            intencao = self._politica(EstadoLocal(ponta,heading,dose), sondar)
            if intencao is None:
                self._contagem["sem_intencao"] += 1
                continue
            delta = _xyz(intencao.deslocamento_mm)
            futuro = instante.tempo_s + intencao.duracao_s
            if not (isfinite(futuro) and futuro > instante.tempo_s):
                raise ValueError("Proposta de extensão precisa de duração física positiva")
            destino = _xyz(x+y for x,y in zip(ponta,delta))
            if destino == ponta:
                raise ValueError("Deslocamento nulo não constitui crescimento")
            self._agenda.agendar(futuro, PropostaDistal(origem,ponta,destino))
            self._pendentes[origem] = futuro
            self._contagem["propostas_agendadas"] += 1
        return lote, obs
