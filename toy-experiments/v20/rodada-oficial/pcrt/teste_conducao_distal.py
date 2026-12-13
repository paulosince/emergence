"""Verificação temporal mínima; movimentos são fixtures, nunca estimativas NB."""
import unittest
from types import SimpleNamespace

import numpy as np

from campo_ponta import IndicePortas, PortaAtlas
from conducao_distal import BocaAberta, ConducaoDistal, TrechoAceito, agendar_bocas_validadas
from encaminhar import ENTREGA
from estado_ustr import ParametrosCaptacao
from leitura_setores import LeituraSetores
from percorrer_cpro import BOCA, PONTA
from pos_cpro import PosCpro
from relogio_causal import RelogioCausal

ORIGEM = (0, 1, 2)

def entrada(t, magnitudes, tipo=BOCA):
    r=np.zeros(len(magnitudes),dtype=ENTREGA)
    r["tempo_s"]=r["chegada_s"]=t
    r["magnitude"]=magnitudes
    r["faixa"],r["ponto"],r["tipo"]=1,2,tipo
    return r

class PulsoDistal(unittest.TestCase):
    def montar(self, t=2., preparar=True):
        agenda=RelogioCausal([entrada(t,[1.,2.])])
        c=ConducaoDistal(agenda,velocidade_mm_s=1.)
        if preparar:
            agenda.agendar(1.,BocaAberta(ORIGEM,(0.,0.,0.)))
            agenda.agendar(1.25,TrechoAceito(ORIGEM,(0.,0.,0.),(1.,0.,0.)))
        return agenda,c

    def test_pulso_alcanca_apenas_o_trecho_que_existir_no_instante(self):
        a,c=self.montar()
        a.agendar(2.5,TrechoAceito(ORIGEM,(1.,0.,0.),(1.,1.,0.)))
        for t in (1.,1.25,2.,2.5,3.):
            i=a.proximo()
            self.assertEqual(i.tempo_s,t)
            self.assertEqual(c.resolver_pontas(i),())
        self.assertEqual(c.contagem()["em_percursao"],2)
        i=a.proximo()
        self.assertEqual(i.tempo_s,4.)
        p=c.resolver_pontas(i)
        self.assertEqual([x.xyz_mm for x in p],[(1.,1.,0.)]*2)
        self.assertEqual(sorted(x.magnitude for x in p),[1.,2.])
        self.assertIsNone(a.proximo())

    def test_ponta_no_mesmo_instante_do_crescimento_nao_e_forcada(self):
        a,c=self.montar()
        a.agendar(3.,TrechoAceito(ORIGEM,(1.,0.,0.),(1.,1.,0.)))
        while (i:=a.proximo()) is not None:
            self.assertEqual(c.resolver_pontas(i),())
        self.assertEqual(c.contagem()["empates_na_ponta"],2)

    def test_boca_sem_trajeto_vivo_e_erro_e_nao_emite_por_fallback(self):
        a,c=self.montar(preparar=False)
        with self.assertRaises(ValueError):
            c.resolver_pontas(a.proximo())

    def test_boca_realmente_aberta_do_registro_e_captacao_posterior(self):
        a=RelogioCausal([entrada(2.,[1.]),entrada(3.,[3.],PONTA)])
        c=ConducaoDistal(a,velocidade_mm_s=1.)
        self.assertEqual(agendar_bocas_validadas(a,{
            ORIGEM:SimpleNamespace(aberta=True,tempo=[1.],xyz=[0.,0.,0.]),
            (1,1,2):SimpleNamespace(aberta=False,tempo=[1.],xyz=[0.,0.,0.])}),1)
        campo=IndicePortas(alcance_mm=.5)
        campo.posicionar(PortaAtlas(7, 2,(.125,0.,0.)))
        s=LeituraSetores({(7,2):ParametrosCaptacao(1.,5.,.01,.01,.6)})
        ponte=PosCpro(a,campo,s,resposta_do_meio=lambda d,m:(d,m))
        acha=[]
        while (i:=a.proximo()) is not None:
            acha.extend(ponte.resolver(i,resolver_pontas=c.resolver_pontas))
        self.assertEqual(len(acha),1)
        self.assertEqual(acha[0].tempo_s,2.125)
        self.assertEqual(ponte.contagem()["boca"],1)
        self.assertEqual(ponte.contagem()["ponta_no_feixe"],1)
        self.assertEqual(ponte.contagem()["dose_captada"],1)

if __name__=="__main__":
    unittest.main()
