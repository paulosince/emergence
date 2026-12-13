"""Verificação de montagem, sem áudio nem parâmetros experimentais."""
import unittest
from campo_ponta import IndicePortas
from conducao_distal import BocaAberta, ConducaoDistal
from geometria_distal import GeometriaDistal
from leitura_setores import LeituraSetores
from mundo_distal import IntencaoDistal, MundoDistal, OportunidadeCrescimento
from pos_cpro import PosCpro
from relogio_causal import RelogioCausal


class Contrato(unittest.TestCase):
    def test_proposta_local_so_existe_com_oportunidade_e_depois_do_atraso(self):
        a = RelogioCausal([])
        c = ConducaoDistal(a, velocidade_mm_s=1.)
        g = GeometriaDistal(a, passo_max_mm=.1, separacao_mm=.01,
                            dentro_do_dominio=lambda *_: True)
        pos = PosCpro(a, IndicePortas(alcance_mm=.1), LeituraSetores({}),
                      resposta_do_meio=lambda *_:None)
        def politica(e, sondar):
            with self.assertRaises(ValueError):
                sondar((0,0,1))
            self.assertEqual(sondar((0,0,.04)), .04)
            self.assertEqual(e.suporte,3.)
            return IntencaoDistal((.05,0,0), .5)
        mundo = MundoDistal(a,g,c,pos,politica_local=politica,
                            raio_sondagem_mm=.05,ler_retorno=lambda p:p[2])
        k=(0,0,0)
        a.agendar(1., BocaAberta(k,(0,0,0)))
        mundo.passo()
        self.assertIsNone(mundo.passo())
        a.agendar(2., OportunidadeCrescimento(k,3.))
        mundo.passo()
        self.assertEqual(g.estado_ponta(k)[0], (0,0,0))
        self.assertIsNone(mundo.passo(ate_s=2.4))
        mundo.passo()
        self.assertEqual(g.estado_ponta(k)[0], (.05,0,0))
        self.assertEqual(c.contagem()["trechos_aceitos"],1)
        self.assertEqual(mundo.contagem()["propostas_pendentes"],0)
        self.assertIsNone(mundo.passo())
