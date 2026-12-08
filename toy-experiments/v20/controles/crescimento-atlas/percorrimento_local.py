"""Percorrimento, crescimento e expansão para o controle local da V20.

Os parâmetros são fornecidos pelo controle em mm e ms. Não há valor biológico
implícito nem identidade de alvo. As referências numéricas da trilha são
para observação, não para encontrar outra unidade ou aceitar ligação.
"""
from collections import deque
from dataclasses import dataclass, field
from math import pi, sin, isfinite
import numpy as np


@dataclass
class PontaLivre:
    posicao: np.ndarray
    velocidade_conducao: float
    duracao_pulso: float
    ganho: float
    comprimento: float = 0.0
    fila: deque = field(default_factory=deque)
    pulsos: deque = field(default_factory=deque)

    def __post_init__(self):
        self.posicao = np.asarray(self.posicao, dtype=float).copy()
        if not all(isfinite(x) and x > 0 for x in (self.velocidade_conducao, self.duracao_pulso, self.ganho)):
            raise ValueError("condução, duração e ganho precisam ser explícitos e positivos")

    def incidiu_na_origem(self, tempo, magnitude):
        if not isfinite(tempo) or not isfinite(magnitude) or magnitude <= 0:
            raise ValueError("incidência inválida")
        if self.fila and tempo < self.fila[-1][0]:
            raise ValueError("a entrada precisa estar ordenada no relógio")
        self.fila.append((float(tempo), float(magnitude)))

    def chegou_na_ponta(self, tempo):
        """Libera somente quando o sinal alcançou o comprimento construído.

        Se a ponta anda antes da chegada, o sinal ainda precisa atravessar
        o trecho acrescido. O passo só limita a observação de chegada, não
        arredonda nem apaga o tempo nativo da incidência de origem.
        """
        chegadas = []
        duracao = self.duracao_pulso
        while self.fila:
            origem, m = self.fila[0]
            if origem > tempo or (tempo - origem) * self.velocidade_conducao + 1e-12 < self.comprimento:
                break
            self.fila.popleft()
            self.pulsos.append((tempo, m))
            chegadas.append((origem, m))
        while self.pulsos and tempo - self.pulsos[0][0] >= duracao:
            self.pulsos.popleft()
        return chegadas

    def avancar(self, t, dt, direcao, limite=float("inf")):
        """Integral exata dos pulsos em sino no intervalo, em mm."""
        if not isfinite(dt) or dt <= 0 or limite < 0:
            raise ValueError("passo ou limite inválido")
        duracao = self.duracao_pulso
        def F(idade):
            z = min(1.0, max(0.0, idade / duracao))
            return z - sin(2*pi*z)/(2*pi)
        # F é a integral normalizada de 2*sin²(pi*u).
        trecho = min(limite, self.ganho * sum(
            m * (F(t + dt - inicio) - F(t - inicio)) for inicio, m in self.pulsos))
        v = np.asarray(direcao, float)
        norma = np.linalg.norm(v)
        inicial = self.posicao.copy()
        if trecho > 0 and norma > 0:
            self.posicao += (trecho / norma) * v
            self.comprimento += trecho
        return inicial, self.posicao.copy()


@dataclass(frozen=True)
class ExpansaoUstr:
    """A candidata fica inativa até o fim do avanço desde a ponta de origem."""
    inicio: float
    duracao: float
    ponta: tuple
    destino: tuple

    def __post_init__(self):
        if not isfinite(self.inicio) or not isfinite(self.duracao) or self.duracao <= 0:
            raise ValueError("a duração positiva da expansão deve ser definida no controle")

    def estado(self, tempo):
        f = min(1.0, max(0.0, (tempo - self.inicio) / self.duracao))
        q = np.asarray(self.ponta) + f * (np.asarray(self.destino) - self.ponta)
        return q, tempo >= self.inicio + self.duracao
