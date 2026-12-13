"""Verificação de contrato do relógio/atlas; não é uma rodada."""
import unittest
import numpy as np
from campo_ponta import IndicePortas, PortaAtlas, PulsoPonta
from estado_ustr import ParametrosCaptacao
from leitura_setores import LeituraSetores
from pos_cpro import PosCpro
from relogio_causal import RelogioCausal
from encaminhar import ENTREGA
from percorrer_cpro import BOCA, PONTA

class Campo(unittest.TestCase):
    def processo(self):
        entradas = np.zeros(2, dtype=ENTREGA)
        entradas["tempo_s"] = [1., 1.]
        entradas["tipo"] = [BOCA, PONTA]
        agenda = RelogioCausal([entradas])
        campo = IndicePortas(alcance_mm=.1)
        campo.posicionar(PortaAtlas(1, 0, (-.051,0,0)))
        campo.posicionar(PortaAtlas(2, 0, (.080,0,0)))
        campo.posicionar(PortaAtlas(3, 0, (-.080,.080,0)))
        p = ParametrosCaptacao(1., 5., .01, .01, .6)
        setores = LeituraSetores({(n,0):p for n in (1,2,3)})
        pos = PosCpro(agenda,campo,setores,resposta_do_meio=lambda d,m:(d+.01,m/(1+d)))
        return agenda, campo, pos

    def test_boca_sozinha_nao_emite(self):
        a,_,p = self.processo()
        self.assertEqual(p.resolver(a.proximo(),resolver_pontas=lambda _:()),())
        self.assertEqual(p.contagem(),{"boca":1,"ponta_no_feixe":1})
        self.assertIsNone(a.proximo())

    def test_captacao_atrasada_usa_mesmas_coordenadas_atlas(self):
        a,c,p = self.processo()
        self.assertEqual(p.resolver(a.proximo(),resolver_pontas=lambda i:(PulsoPonta(i.tempo_s,(0,0,0),1.),)),())
        self.assertIsNone(a.proximo(ate_s=1.02))
        self.assertEqual(p.contagem()["portas_no_alcance"],2)
        c.posicionar(PortaAtlas(2,0,(.081,0,0)))
        row, = p.resolver(a.proximo(),resolver_pontas=lambda _:())
        self.assertEqual(row.corpo,1)
        self.assertAlmostEqual(row.tempo_s,1.061)
        self.assertEqual(row.leitura.motivo,"sem_chegada")
        self.assertEqual(p.resolver(a.proximo(),resolver_pontas=lambda _:()),())
        self.assertEqual((p.contagem()["dose_captada"],p.contagem()["porta_mudou_antes_da_captacao"]),(1,1))

    def test_atraso_zero_nao_passa(self):
        a,c,_ = self.processo()
        i=a.proximo()
        with self.assertRaises(ValueError):
            c.agendar_captacao(a,PulsoPonta(i.tempo_s,(0,0,0),1.), resposta_do_meio=lambda d,m:(0.,m))
        self.assertIsNone(a.proximo())

if __name__ == "__main__":
    unittest.main()
