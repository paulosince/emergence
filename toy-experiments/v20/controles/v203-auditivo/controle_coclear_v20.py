"""Parâmetros instrumentais herdados do controle V20 original."""
from dataclasses import dataclass
import numpy as np

AX = np.vstack((np.eye(3), -np.eye(3)))


@dataclass(frozen=True)
class Provisorio:
    cubo: float = .02            # mm; resolução da geometria de partida
    passo: float = .1            # ms, menor que 1 ms; eventos nativos preservados
    velocidade: float = .3       # mm/ms; valor de referência da bancada histórica
    pulso: float = 20.           # ms; controle instrumental, não janela de seleção
    ganho: float = .02           # mm por incidência unitária; 1 cubo para o controle
    glut: float = .04            # suporte espacial de controle; separado de ITS
    its: float = .06
    alcance_ustr: float = .06    # 3 cubos; território previamente discutido
    contato: float = .02
    limiar_glut: float = .16     # escala do sinal da bancada, não concentração NB
    limiar_its: float = .12
    expiracao_sinal: float = 2.  # ms; suporte temporal de controle
    expansao: float = 20.        # ms; hipótese de engenharia deste controle


