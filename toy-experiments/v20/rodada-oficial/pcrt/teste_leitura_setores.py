"""Contrato de chegada física, não experimento com áudio ou VMs."""
import unittest
from canal_ustr import CanalUstr, Contato
from estado_ustr import ParametrosCaptacao
from leitura_setores import Exposicao, LeituraSetores
from relogio_causal import RelogioCausal


def executar(origem, destino, distrator, trocar_ordem=False):
    agenda = RelogioCausal([])
    rede = CanalUstr(agenda, [Contato(origem, 1, destino, 2, .1)])
    p = ParametrosCaptacao(1., 5., .01, .01, .6)  # apenas fixture
    leitura = LeituraSetores({(destino, 2):p,(distrator, 3):p})
    for evento in [Exposicao(destino, 2, 3.),Exposicao(distrator, 3, 9.)][::(-1 if trocar_ordem else 1)]:
        agenda.agendar(1., evento)
    anterior = leitura.resolver_instante(agenda.proximo())
    assert all(x.leitura.motivo=="sem_chegada" for x in anterior)
    assert rede.emitir(origem, 1, (1.,)) == 1
    assert agenda.proximo(ate_s=1.05) is None
    chegou = agenda.proximo()
    assert chegou.tempo_s == 1.1
    row, = leitura.resolver_instante(chegou)
    assert (row.corpo,row.porta) == (destino,2)
    assert row.leitura.motivo == "oportunidade_seletiva"
    assert agenda.proximo() is None
    return row.leitura

class Contrato(unittest.TestCase):
    def test_apenas_porta_fisica_e_depois_do_atraso(self):
        self.assertGreater(executar(1, 2, 3).modulacao, 0.)

    def test_renomear_e_reordenar_nao_muda_fisica(self):
        self.assertEqual(executar(1, 2, 3), executar(99, 7, 5, True))

if __name__ == "__main__":
    unittest.main()
