"""Condução em trajetos pós-Cpro realmente aceitos pelo mundo.

Estende o contrato temporal da entrada: trechos crescem por passos já
resolvidos pela física; pulsos jamais leem crescimento futuro. Nesta fase,
uma continuação de Upro tem só a ponta do tronco, anterior ao Tiamat.
"""
from collections import Counter, deque
from dataclasses import dataclass, field
from math import dist, isfinite

from campo_ponta import PulsoPonta
from percorrer_cpro import BOCA

# Chave de auditoria/roteamento pelo interior do trajeto, nunca carrega para o campo.
Origem = tuple[int, int, int]
XYZ = tuple[float, float, float]


@dataclass(frozen=True, slots=True)
class BocaAberta:
    origem: Origem
    xyz_mm: XYZ
    tangente_mm: XYZ | None = None


@dataclass(frozen=True, slots=True)
class TrechoAceito:
    """Crescimento físico já aceito; anterior tem de ser a ponta anterior."""
    origem: Origem
    anterior_mm: XYZ
    nova_mm: XYZ


@dataclass(frozen=True, slots=True)
class _VerificarPonta:
    origem: Origem


@dataclass(slots=True)
class _Trajeto:
    ponta_mm: XYZ
    comprimento_mm: float = 0.
    fila: deque = field(default_factory=deque)
    checar_s: float | None = None


def _xyz(coords):
    pos = tuple(float(x) for x in coords)
    if len(pos)!=3 or not all(map(isfinite,pos)):
        raise ValueError("Coordenada pós-Cpro inválida")
    return pos


class ConducaoDistal:
    def __init__(self, agenda, *, velocidade_mm_s):
        v = float(velocidade_mm_s)
        if not (isfinite(v) and v > 0):
            raise ValueError("Velocidade de condução distal precisa ser explícita e positiva")
        self.agenda = agenda
        self.v = v
        self._trajetos = {}
        self._contagem = Counter()
        self._ultimo = float("-inf")
        self._chegadas_reais = ()

    def contagem(self):
        return dict(self._contagem) | {"em_percursao":sum(len(x.fila) for x in self._trajetos.values())}

    def chegadas_reais(self):
        """Envelope do mundo e incidência, apenas para o último lote."""
        return self._chegadas_reais

    def _chegada(self, trajeto):
        t, _ = trajeto.fila[0]
        chegada = t + trajeto.comprimento_mm / self.v
        if not isfinite(chegada) or (trajeto.comprimento_mm>0 and chegada <= t):
            raise ValueError("Tempo de condução fora da resolução do relógio")
        return chegada

    def resolver_pontas(self, instante):
        """Resolve lote inteiro em ordem física, não em ordem serial.

        Pulso que empata com o passo de crescimento não é contado como
        liberação: segue em auditoria como empate, a ser tratado explicitamente
        antes de congelar o protocolo. Pulsos ainda em percurso não emitem na
        boca. Retorna apenas magnitudes na posição atual, sem ID de origem.
        """
        t = instante.tempo_s
        if t != self.agenda.agora_s or t <= self._ultimo:
            raise ValueError("O condutor exige um lote por instante compartilhado")
        self._ultimo = t
        aberturas, trechos, checar = {}, {}, set()
        for evento in instante.internos:
            if isinstance(evento, (BocaAberta, TrechoAceito)):
                destino = aberturas if isinstance(evento,BocaAberta) else trechos
                if evento.origem in destino:
                    raise ValueError("Dois estados físicos da mesma ponta num instante")
                destino[evento.origem] = evento
            elif isinstance(evento,_VerificarPonta):
                checar.add(evento.origem)
        tocados = checar | trechos.keys() | aberturas.keys()
        for k, boca in aberturas.items():
            if k in self._trajetos or k in trechos:
                raise ValueError("O crescimento pós-Cpro começa depois de abrir a boca")
            self._trajetos[k] = _Trajeto(_xyz(boca.xyz_mm))
            self._contagem["bocas_instaladas"] += 1
        if instante.incidencias is not None:
            for r in instante.incidencias:
                if r["tipo"] != BOCA:
                    continue
                k = tuple(int(r[x]) for x in ("lado","faixa","ponto"))
                tr = self._trajetos.get(k)
                if tr is None:
                    raise ValueError("Chegada BOCA sem geometria atual da boca")
                m = float(r["magnitude"])
                if float(r["chegada_s"])!=t or not (isfinite(m) and m>0):
                    raise ValueError("Chegada BOCA inconsistente no lote")
                tr.fila.append((t,m))
                tocados.add(k)
                self._contagem["entradas_distais"] += 1

        saida, observador = [], []
        for k in sorted(tocados):
            tr = self._trajetos.get(k)
            if tr is None:
                raise ValueError("Passo físico para uma ponta sem boca")
            if k in checar:
                if tr.checar_s!=t:
                    raise ValueError("Checagem distal fora do instante agendado")
                tr.checar_s = None
            atual = tr.ponta_mm
            mover = trechos.get(k)
            if mover is not None:
                proxima = _xyz(mover.nova_mm)
                if _xyz(mover.anterior_mm)!=atual or proxima==atual:
                    raise ValueError("Descontinuidade na extensão da Upro")
            while tr.fila:
                alcance = self._chegada(tr)
                if alcance > t:
                    break
                if alcance < t:
                    raise ValueError("Condução distal deixou passar o instante de alcance")
                _,m = tr.fila.popleft()
                if mover is not None:
                    self._contagem["empates_na_ponta"] += 1
                else:
                    pulso = PulsoPonta(t,atual,m)
                    saida.append(pulso)
                    observador.append((k,pulso))
                    self._contagem["pulsos_alcancaram_ponta"] += 1
            if mover is not None:
                novo = tr.comprimento_mm + dist(atual,proxima)
                if not isfinite(novo) or novo <= tr.comprimento_mm:
                    raise ValueError("Trecho fora da escala do atlas")
                tr.ponta_mm, tr.comprimento_mm = proxima, novo
                self._contagem["trechos_aceitos"] += 1
            if tr.fila and tr.checar_s is None:
                chegada = self._chegada(tr)
                self.agenda.agendar(chegada,_VerificarPonta(k))
                tr.checar_s = chegada
        self._chegadas_reais = tuple(observador)
        return tuple(saida)


def agendar_bocas_validadas(agenda, trilhas):
    """Instala só as bocas realmente abertas nos dois registros UPRO v1."""
    n = 0
    for k,tr in trilhas.items():
        if tr.aberta:
            xyz = _xyz(tr.xyz[-3:])
            tangente = None
            for i in range(len(tr.xyz)-6, -1, -3):
                anterior = _xyz(tr.xyz[i:i+3])
                if anterior != xyz:
                    tangente = tuple(b-a for a,b in zip(anterior,xyz))
                    break
            agenda.agendar(float(tr.tempo[-1]),BocaAberta(k,xyz,tangente))
            n += 1
    return n
