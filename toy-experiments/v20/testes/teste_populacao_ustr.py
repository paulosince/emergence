import sys, unittest
from pathlib import Path
import numpy as np
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "simulacao"))
from populacao_ustr import cotas_por_faixa, sortear, IndiceUstr

class Ustr(unittest.TestCase):
    def test_densidade_por_volume_e_soma(self):
        volumes = np.array([120, 230, 170, 410])
        c = cotas_por_faixa(volumes, [3, 2.5, 1.5, 1], 190)
        self.assertEqual(c.sum(), 190)
        self.assertTrue((np.diff(c / volumes) < 0).all())

    def test_capacidade_e_cobertura(self):
        np.testing.assert_array_equal(cotas_por_faixa([2, 1, 15], [99, 2, 1], 17), [2, 1, 14])
        np.testing.assert_array_equal(cotas_por_faixa([2, 1, 15], [99, 2, 1], 18), [2, 1, 15])
        np.testing.assert_array_equal(cotas_por_faixa([2, 1, 15], [99, 2, 1], 3), [1, 1, 1])

    def test_sorteio_reprodutivel_sem_repetir_cubo(self):
        g = [np.array([(x, y, z) for y in range(11) for z in range(17)]) for x in range(4)]
        a, c = sortear(g,[4,3,2,1],50,semente=42)
        b, d = sortear(g,[4,3,2,1],50,semente=42)
        q, e = sortear(g,[4,3,2,1],50,semente=19)
        np.testing.assert_array_equal(a,b)
        np.testing.assert_array_equal(c,d)
        np.testing.assert_array_equal(d,e)
        self.assertFalse((q == a).all())
        self.assertEqual(len(np.unique(a,axis=0)),50)

    def test_indice_acha_corpo_cuja_ponta_pode_receber(self):
        indice=IndiceUstr([[0,0,0],[4,0,0],[7,0,0],[30,0,0]])
        self.assertEqual(indice.candidatas([0,0,0],3,2),[0,1])

    def test_rejeita_perfil_e_saturacao(self):
        for v,p,n in [([1,3],[2,1],5),([1,3],[1,2],3),([1,3],[2,1],1)]:
            with self.assertRaises(ValueError):
                cotas_por_faixa(v,p,n)
if __name__=="__main__":
    unittest.main(verbosity=2)
