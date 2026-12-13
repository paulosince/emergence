"""Verificações do contrato físico de trechos, não ensaio de estímulo."""
import unittest

from conducao_distal import BocaAberta, ConducaoDistal, TrechoAceito
from geometria_distal import GeometriaDistal, PropostaDistal, distancia_segmentos
from relogio_causal import RelogioCausal


def x(a,b=0.,c=0.):
    return a,b,c


class Contrato(unittest.TestCase):
    def montar(self, mascara=lambda a,b: True):
        agenda = RelogioCausal([])
        g = GeometriaDistal(agenda, passo_max_mm=2., separacao_mm=.05,
                            dentro_do_dominio=mascara)
        c = ConducaoDistal(agenda, velocidade_mm_s=1.)
        def passo(t,*eventos):
            for evento in eventos:
                agenda.agendar(t,evento)
            r = g.resolver(agenda.proximo())
            c.resolver_pontas(r)
            return r.internos
        return passo,g,c

    def test_cruzamento_interno_e_separacao_acima(self):
        self.assertAlmostEqual(distancia_segmentos(x(-1),x(1),x(0,-1,.04),x(0,1,.04)), .04)
        self.assertAlmostEqual(distancia_segmentos(x(-1),x(1),x(-1,0,1),x(1,0,1)), 1.)

    def test_conflito_simultaneo_independe_da_ordem(self):
        a,b=(0,0,0),(1,0,0)
        A=PropostaDistal(a,x(-1),x(1))
        B=PropostaDistal(b,x(0,-1),x(0,1))
        for lote in ((A,B),(B,A)):
            passo,g,c=self.montar()
            passo(1., BocaAberta(a,A.anterior_mm), BocaAberta(b,B.anterior_mm))
            self.assertEqual(passo(2.,*lote),())
            self.assertEqual(g.contagem()["conflito_simultaneo"], 2)
            self.assertEqual(c.contagem().get("trechos_aceitos",0), 0)

    def test_ocupacao_anterior_e_trecho_pai(self):
        a,b=(0,0,0),(1,0,0)
        passo,g,c=self.montar()
        passo(1.,BocaAberta(a,x(-1)),BocaAberta(b,x(0,-1)))
        self.assertEqual(passo(2.,PropostaDistal(a,x(-1),x(0))), (TrechoAceito(a,x(-1),x(0)),))
        self.assertEqual(passo(3.,PropostaDistal(a,x(0),x(1)),PropostaDistal(b,x(0,-1),x(0,1))),
                         (TrechoAceito(a,x(0),x(1)),))
        self.assertEqual(passo(4.,PropostaDistal(a,x(1),x(.5))), ())
        self.assertEqual(c.contagem()["trechos_aceitos"], 2)
        self.assertEqual(g.contagem()["colisao_com_ocupacao"], 1)
        self.assertEqual(g.contagem()["reentrada_no_trecho_pai"], 1)

    def test_mascara_recebe_trecho_e_descontinuidade_e_recusada(self):
        a=(0,0,0)
        passo,g,_=self.montar(lambda u,v:(u,v)!=(x(0),x(1)))
        passo(1., BocaAberta(a,x(0)))
        self.assertEqual(passo(2.,PropostaDistal(a,x(0),x(1))), ())
        self.assertEqual(g.contagem()["fora_do_dominio"], 1)
        with self.assertRaises(ValueError):
            passo(3.,PropostaDistal(a,x(1),x(2)))

    def test_passos_menores_que_espessura_nao_colidem_com_o_proprio_cabo_reto(self):
        a=(0,0,0)
        passo,g,c=self.montar()
        passo(1., BocaAberta(a,x(0)))
        for i in range(12):
            antes,depois=x(i/100),x((i+1)/100)
            self.assertEqual(passo(2.+i,PropostaDistal(a,antes,depois)),
                             (TrechoAceito(a,antes,depois),))
        self.assertEqual(c.contagem()["trechos_aceitos"], 12)
