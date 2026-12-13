"""Canal físico entre portas locais de Ustrs, sem endereço no sinal.

Aqui o mundo instala somente contatos medidos e seus tempos de transmissão
já definidos pelo protocolo. O envio é por porta física local; chegar não
obriga retransmitir ou responder. A seletividade tem de ser avaliada a partir
do sinal recebido e do estado do próprio setor em outro módulo. Nenhuma
velocidade, limiar de campo ou duração de memória é escolhida aqui.
"""
from dataclasses import dataclass
from math import isfinite


@dataclass(frozen=True, slots=True)
class Contato:
    corpo_a: int
    porta_a: int
    corpo_b: int
    porta_b: int
    duracao_s: float


@dataclass(frozen=True, slots=True)
class Recepcao:
    """Envelope espacial usado pelo motor, não visível como pista à Ustr."""
    corpo: int
    porta: int
    sinal: tuple[float, ...]


class CanalUstr:
    def __init__(self, agenda, contatos):
        self._agenda = agenda
        self._saidas = {}
        for c in contatos:
            if c.corpo_a == c.corpo_b or not isfinite(c.duracao_s) or c.duracao_s <= 0:
                raise ValueError("Contato precisa interligar corpos distintos com duração positiva")
            a, b = (c.corpo_a,c.porta_a), (c.corpo_b,c.porta_b)
            for uma, outra in ((a,b),(b,a)):
                v = self._saidas.setdefault(uma,{})
                if outra in v:
                    raise ValueError("Mesmo contato físico definido duas vezes")
                v[outra] = c.duracao_s

    def emitir(self, corpo, porta, amostra):
        """Entrega uma amostra de campo a terminais efetivamente alcançáveis.

        Esta porta pode ter mais de um contato físico. A amostra contém
        grandezas do sinal, nunca lista de caminho, ID de Upro/Uint, ID de
        episódio ou destino global. O atraso físico não é uma janela hebbiana.
        O limiar de emissão não pertence ao canal.
        """
        sinal = tuple(float(x) for x in amostra)
        if not sinal or not all(map(isfinite,sinal)):
            raise ValueError("Amostra de campo inválida")
        agora = self._agenda.agora_s
        if not isfinite(agora):
            raise ValueError("A emissão deve ocorrer em um instante resolvido do mundo")
        chegadas=[]
        for (vizinha,destino), atraso in self._saidas.get((corpo,porta),{}).items():
            t = agora + atraso
            if not isfinite(t) or t <= agora:
                raise ValueError("Duração do contato fora da resolução do relógio")
            chegadas.append((t,Recepcao(vizinha,destino,sinal)))
        for t, recepcao in chegadas:
            self._agenda.agendar(t,recepcao)
        return len(chegadas)
