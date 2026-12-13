"""Afastamento inicial de vizinhas, seguido de leitura guiada do campo.

Hipótese de implementação, não lei neurobiológica medida. Não conhece
a posição de um alvo, o ID das pontas próximas nem a geometria futura.
"""
from dataclasses import dataclass
from math import fsum, hypot, isfinite

from mundo_distal import IntencaoDistal, MundoDistal


def _unit(x):
    n = hypot(*x) if x is not None else 0.
    return tuple(z/n for z in x) if n else None


def _dot(x,y):
    return fsum(a*b for a,b in zip(x,y))


@dataclass(frozen=True, slots=True)
class ParametrosBrotamento:
    alcance_mm: float
    passo_mm: float
    velocidade_mm_s: float
    sonda_mm: float
    piso_gradiente_por_mm: float
    peso_lateral: float

    def __post_init__(self):
        positivos = (self.alcance_mm,self.passo_mm,self.velocidade_mm_s,
                     self.sonda_mm,self.peso_lateral)
        if not (all(isfinite(v) and v > 0 for v in positivos)
                and isfinite(self.piso_gradiente_por_mm) and self.piso_gradiente_por_mm >= 0):
            raise ValueError("Informar parâmetros físicos explícitos de brotamento")


class BrotarDepoisGuiar:
    def __init__(self, parametros):
        self.p = parametros

    def __call__(self, estado, sondar):
        p = self.p
        if not (isfinite(estado.suporte) and estado.suporte > 0):
            raise ValueError("A ponta exige suporte físico positivo")
        heading = _unit(estado.avancou_mm) or _unit(estado.direcao_saida_mm)
        if heading is None:
            return None  # Sem tangente registrada não adivinha a direção da boca.
        if not estado.janela_aberta and (estado.avancou_mm is None or estado.vizinhas_mm):
            # Deslocamento relativo medido, não identidade. Com vizinhos simétricos
            # não se inventa uma direção preferencial; a exclusão pode deter a ponta.
            eixo = _unit(estado.direcao_saida_mm) or heading
            parcelas = []
            for dx in estado.vizinhas_mm:
                n = hypot(*dx)
                if 0 < n < p.alcance_mm:
                    parcelas.append(tuple(-v/n * (1-n/p.alcance_mm) for v in dx))
            rep = tuple(fsum(v[k] for v in parcelas) for k in range(3))
            proj = _dot(rep,eixo)
            lateral = tuple(x-proj*y for x,y in zip(rep,eixo))
            rumo = _unit(tuple(x+p.peso_lateral*y for x,y in zip(eixo,lateral)))
            fase = "espalhar"
        else:
            grad = []
            for k in range(3):
                delta = tuple(p.sonda_mm if j==k else 0. for j in range(3))
                mais = sondar(delta)
                menos = sondar(tuple(-x for x in delta))
                if any(not isfinite(v) or v<0 for v in (mais,menos)):
                    raise ValueError("Campo de guiamento deve ter concentração não negativa")
                grad.append((mais-menos)/(2*p.sonda_mm))
            norma = hypot(*grad)
            rumo = _unit(grad) if norma>p.piso_gradiente_por_mm else heading
            fase = "guiar" if norma>p.piso_gradiente_por_mm else "explorar"
        passo = tuple(p.passo_mm*v for v in rumo)
        return IntencaoDistal(passo,p.passo_mm/p.velocidade_mm_s,fase)


def montar_brotamento(agenda, geometria, condutor, pos_cpro, *, retorno, parametros):
    """Montagem da regra com pulsos realmente chegados e campo do mesmo relógio."""
    return MundoDistal(agenda,geometria,condutor,pos_cpro,
        politica_local=BrotarDepoisGuiar(parametros),
        raio_sondagem_mm=parametros.sonda_mm,ler_retorno=retorno.ler,
        alcance_vizinho_mm=parametros.alcance_mm,suporte_da_ponta=True)
