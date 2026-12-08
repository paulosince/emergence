"""Contatos iniciais Ustr–Ustr para o controle com territórios esféricos.

Unidades em milímetros. O raio é obrigatório: tamanho do símbolo, alcance
de detecção e território de conexão não são equivalentes. Este módulo não
define qual modelo geométrico vai para a rodada oficial.
"""
import numpy as np
from scipy.spatial import cKDTree


def contatos_iniciais_esfericos(centros_mm, *, raio_mm):
    """Pares não dirigidos (i < j), uma vez por contato, inclusive tangência.

    Os índices são apenas a representação da conexão descoberta localmente.
    Não entram no predicado de contato. Forneça centros no mesmo referencial.
    """
    r = float(raio_mm)
    if not np.isfinite(r) or r <= 0 or not np.isfinite(2 * r):
        raise ValueError("raio territorial explícito, finito e positivo")
    pontos = np.asarray(centros_mm, dtype=np.float64)
    if pontos.ndim != 2 or pontos.shape[1] != 3 or not np.isfinite(pontos).all():
        raise ValueError("centros esperados: array finito N × 3 em mm")
    return cKDTree(pontos).query_pairs(2 * r, eps=0, output_type="ndarray")
