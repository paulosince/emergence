"""Contratos do motor, com escalas de fixture; não é outro ensaio com áudio."""
from dataclasses import replace
from types import SimpleNamespace
import unittest
import numpy as np

from brotamento import BrotarDepoisGuiar, ParametrosBrotamento, montar_brotamento
from campo_ponta import IndicePortas
from conducao_distal import ConducaoDistal, TrechoAceito, agendar_bocas_validadas
from encaminhar import ENTREGA
from geometria_distal import GeometriaDistal
from leitura_setores import LeituraSetores
from mundo_distal import EstadoLocal, ObservacaoExtensao
from percorrer_cpro import BOCA, PONTA
from pos_cpro import PosCpro
from relogio_causal import RelogioCausal

P = ParametrosBrotamento(.06,.06,.12,.03,0.,2.)
A, B = (0,1,2), (0,1,3)


def entrada(t, a=A, b=B, tipo=BOCA):
    q = np.zeros(2,dtype=ENTREGA)
    q["tempo_s"] = q["chegada_s"] = t
    q["magnitude"] = (3.,5.)
    q["lado"],q["faixa"],q["ponto"] = zip(a,b)
    q["tipo"] = tipo
    return q


def trilha(y):
    return SimpleNamespace(aberta=True,tempo=[0.,1.],xyz=[-.1,y,0.,0.,y,0.])


class Verificacao(unittest.TestCase):
    def test_lotes_reais_separam_antes_de_sondar_e_entao_guiam(self):
        def roda(a,b):
            agenda = RelogioCausal([entrada(1.5,a,b, PONTA),entrada(2.,a,b),entrada(4.,a,b)])
            cond = ConducaoDistal(agenda,velocidade_mm_s=1.)
            geo = GeometriaDistal(agenda,passo_max_mm=.061,separacao_mm=.004,
                                  dentro_do_dominio=lambda *_:True)
            pos = PosCpro(agenda,IndicePortas(alcance_mm=.05),LeituraSetores({}),
                          resposta_do_meio=lambda *_:None)
            consultas = []
            def ler(q):
                consultas.append((agenda.agora_s,q))
                return 5+q[0]+2*q[2]
            mundo = montar_brotamento(agenda,geo,cond,pos,
                                     retorno=SimpleNamespace(ler=ler),parametros=P)
            self.assertEqual(agendar_bocas_validadas(agenda,{a:trilha(-.005),b:trilha(.005)}),2)
            for _ in range(3):
                mundo.passo()  # bocas, chegada intrafeixe, pulso depois das bocas
            self.assertEqual(consultas,[])
            lote,_ = mundo.passo()  # primeiro crescimento aceito
            primeira = sorted(e.nova_mm for e in lote.internos if isinstance(e,TrechoAceito))
            self.assertEqual(len(primeira),2)
            self.assertGreater(primeira[1][1]-primeira[0][1],P.alcance_mm)
            registro = [e for e in lote.internos if isinstance(e,ObservacaoExtensao)]
            self.assertEqual(len(registro),2)
            self.assertTrue(all(e.fase=="espalhar" and e.aceita and
                                e.vizinha_antes_mm==.01 and e.vizinha_depois_mm is None
                                for e in registro))
            self.assertEqual(consultas,[])
            while mundo.passo() is not None:
                pass
            self.assertEqual(len(consultas),12)
            self.assertTrue(all(t>4 for t,_ in consultas))
            self.assertEqual(mundo.contagem()["trecho_aceito_espalhar"],2)
            self.assertEqual(mundo.contagem()["trecho_aceito_guiar"],2)
            segunda=sorted(geo.estado_ponta(k)[0] for k in (a,b))
            self.assertTrue(all(q[2]>0 for q in segunda))
            self.assertEqual(pos.contagem()["ponta_no_feixe"],2)
            return primeira, segunda
        self.assertEqual(roda(A,B),roda(B,A))

    def test_desvio_nao_consulta_alvo_antes_da_separacao(self):
        for e in (
            EstadoLocal((0,0,0),None,2.,((0,.01,0),),(1,0,0)),
            EstadoLocal((0,0,0),(1,0,0),2.,((0,.01,0),),(1,0,0)),
        ):
            def proibir(_):
                self.fail("A fase de separação não lê o sinal de guiamento")
            intencao = BrotarDepoisGuiar(P)(e,proibir)
            self.assertLess(intencao.deslocamento_mm[1],0)
            self.assertEqual(intencao.fase,"espalhar")
        a=EstadoLocal((0,0,0),(1,0,0),2.,(),(1,0,0),True)
        self.assertEqual(BrotarDepoisGuiar(P)(a,lambda _:3.).fase,"explorar")
        p=replace(P,piso_gradiente_por_mm=10.)
        self.assertEqual(BrotarDepoisGuiar(p)(a,lambda q:1+q[2]).fase,"explorar")
        self.assertEqual(BrotarDepoisGuiar(P)(a,lambda q:1+q[2]).deslocamento_mm,(0.,0.,P.passo_mm))
