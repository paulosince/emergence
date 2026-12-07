import sys
import unittest
from pathlib import Path
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "simulacao"))
from percorrimento_local import PontaLivre, ExpansaoUstr


class PercorrimentoLocal(unittest.TestCase):
    def test_sem_percorrimento_nao_ha_crescimento_basal(self):
        p=PontaLivre([0,0,0],.3,4,.04)
        p.avancar(0,2,[1,0,0])
        self.assertEqual(p.comprimento,0)

    def test_liberacao_depois_do_percurso(self):
        p=PontaLivre([.3,0,0],.3,4,.04,comprimento=.3)
        p.incidiu_na_origem(.35,1)
        self.assertEqual(p.chegou_na_ponta(1.34),[])
        self.assertEqual(p.chegou_na_ponta(1.35),[(.35,1.)])

    def test_ponta_se_movendo_nao_adianta_chegada(self):
        p=PontaLivre([.3,0,0],.3,4,.04,comprimento=.3)
        p.incidiu_na_origem(0,1)
        p.comprimento += .15
        self.assertEqual(p.chegou_na_ponta(1.4),[])
        self.assertEqual(p.chegou_na_ponta(1.5),[(0.,1.)])

    def test_sobreposicao_soma_e_a_cauda_avanca_sem_nova_entrada(self):
        p=PontaLivre([0,0,0],.3,4,.04)
        p.incidiu_na_origem(0,1); p.chegou_na_ponta(0)
        _,q=p.avancar(0,1,[1,0,0]); self.assertGreater(q[0],0)
        p.incidiu_na_origem(1,1); p.chegou_na_ponta(1.1)
        _,q2=p.avancar(1.1,1,[1,0,0]); self.assertGreater(q2[0]-q[0],q[0])
        _,q3=p.avancar(2.1,1,[1,0,0]); self.assertGreater(q3[0],q2[0])

    def test_ustr_candidata_nao_e_sensor_antes_do_fim(self):
        x=ExpansaoUstr(8,4,(0,0,0),(0,0,.04))
        a, pronta=x.estado(10)
        np.testing.assert_allclose(a,[0,0,.02]); self.assertFalse(pronta)
        a, pronta=x.estado(12)
        np.testing.assert_allclose(a,[0,0,.04]); self.assertTrue(pronta)
