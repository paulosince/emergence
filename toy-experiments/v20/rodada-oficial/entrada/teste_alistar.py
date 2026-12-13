import unittest
import numpy as np
from alistar import alistar
from fluxo_binaural import EVENTO

def lote(es):
    return np.array(es, dtype=EVENTO)

class TestAlistamento(unittest.TestCase):
    def test_sem_seis_nem_faixas_privilegiadas(self):
        primeira=lote([(0.,0.,0,63,0)]+[(.11,.5,b,63,0) for b in range(11)]
                     +[(.11,.25,0,b,1) for b in range(64)])
        ultima=lote([(.19,.75,0,63,0),(.19,1.,4,63,0),(.2,0.,16,63,0),(.2,1.,6,63,0)])
        rotas,audit=alistar([primeira,ultima],[25]*64)
        self.assertEqual([len(r) for r in rotas],[11,64])
        self.assertEqual(rotas[0][0],(63,0,.11,.5,2))
        self.assertEqual(rotas[0][4],(63,4,.11,.5,2))
        self.assertEqual(audit[0]["incidencias_totais"],14)
        self.assertEqual(audit[1]["pontos_ativos_por_faixa"],[1]*64)
        self.assertEqual(rotas[1][-1],(63,0,.11,.25,1))

    def test_invalido_nao_elimina_origens_silenciosamente(self):
        with self.assertRaisesRegex(ValueError,"geometria"):
            alistar([lote([(.1,.5,17,3,1)])],[17]*64)
        with self.assertRaisesRegex(ValueError,"relógio"):
            alistar([lote([(.1,.5,0,3,1)]),lote([(.1,.5,1,3,1)])],[17]*64)

if __name__=="__main__":
    unittest.main()
