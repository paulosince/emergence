import sys, unittest
from pathlib import Path
from collections import deque
import numpy as np
from scipy.spatial.distance import cdist
sys.path.insert(0,str(Path(__file__).resolve().parents[1] / 'simulacao'))
from episodios_ustr import EpisodiosUstr

def campo(q, historico, t):
    if not len(historico): return np.zeros(len(q))
    p=np.concatenate([p for _,p,_ in historico])
    magnitudes=np.concatenate([a*np.exp(-(t-source)/4) for source,_,a in historico])
    return np.maximum(1-cdist(q,p,"sqeuclidean"),0)**2@ magnitudes

class Episodios(unittest.TestCase):
    def configure(self):
        return EpisodiosUstr([[0,0,0],[900,0,0]], [[1,0,0],[-1,0,0]],offset=.5,raio=1.,
                            limiar_glut=.16,limiar_its=.12,raio_contato=.24,campo=campo)

    def empty_uint(self):
        return np.empty((0,3)), np.empty((0,2),bool)

    def test_abre_local_e_fecha_quando_campo_some(self):
        model=self.configure()
        glut=[(0,np.array([[.5,0,0]]), np.array([1.]))]
        self.assertEqual(model.passo(0,glut,[],*self.empty_uint()),[])
        self.assertEqual(model.sensores_ultimo_passo,2)
        out=model.passo(16,[],[],*self.empty_uint())
        self.assertEqual([(x.corpo,x.ponta,x.houve_resposta) for x in out],[(0,0,False)])
        self.assertEqual(model.passo(17,[],[],*self.empty_uint()),[])
        self.assertEqual(model.sensores_ultimo_passo,0)

    def test_its_apenas_nao_abre_e_pode_confirmar_episodio_ativo(self):
        model=self.configure()
        trail=[(0,np.array([[.5,0,0]]), np.array([1.]))]
        self.assertEqual(model.passo(0,[],trail,*self.empty_uint()),[])
        self.assertEqual(model.passo(1,glut:=trail,trail,*self.empty_uint()),[])
        self.assertTrue(model.passo(16,[],[],*self.empty_uint())[0].houve_resposta)

    def test_resposta_por_contato_no_limite_de_fechamento(self):
        model=self.configure()
        trail=[(0,np.array([[.5,0,0]]), np.array([1.]))]
        model.passo(0,trail,[],*self.empty_uint())
        # Contato requer receptor da Uint efetivamente respondendo ao glutamato
        out=model.passo(16,[],[],np.array([[.6,0,0]]),np.array([[True]]))
        self.assertTrue(out[0].houve_resposta)

    def test_novo_corpo_entra_na_busca(self):
        model=self.configure()
        model.adicionar([200,0,0])
        self.assertTrue(model.ocupado([200,0,0],.1))
        self.assertFalse(model.ocupado([211,0,0],.1))
        trail=[(0,np.array([[200.5,0,0]]), np.array([1.]))]
        model.passo(0,trail,[],*self.empty_uint())
        self.assertEqual(model.passo(16,[],[],*self.empty_uint())[0].corpo,2)

if __name__=='__main__': unittest.main(verbosity=2)
