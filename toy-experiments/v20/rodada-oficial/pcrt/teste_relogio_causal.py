"""Invariantes de software, não uma condição/rodada da campanha V20."""
import unittest
import numpy as np
from relogio_causal import RelogioCausal


def lote(items):
    return np.array(items, dtype=[("tempo_s","f8"),("lado","u1"),("magnitude","f4")])


class Relogio(unittest.TestCase):
    def test_compartilhado_com_retorno(self):
        agenda = RelogioCausal([lote([(1,0,.5),(2,0,.5),(2,1,.25)]),
                                lote([(5,1,.125)])])
        a = agenda.proximo()
        self.assertEqual(a.tempo_s, 1)
        agenda.agendar(2, {"tipo":"frente"})
        self.assertIsNone(agenda.proximo(ate_s=1.5))
        self.assertEqual(agenda.agora_s,1)
        b = agenda.proximo(ate_s=2)
        self.assertEqual(list(b.incidencias["lado"]),[0,1])
        self.assertFalse(b.incidencias.flags.writeable)
        self.assertEqual(b.internos,({"tipo":"frente"},))
        for t in (0.,1.,2.,float("nan"),float("inf")):
            with self.assertRaises(ValueError):
                agenda.agendar(t,{"tipo":"retorno"})
        agenda.agendar(4,{"tipo":"retorno"})
        self.assertEqual(agenda.proximo().tempo_s,4)
        self.assertEqual(agenda.proximo().tempo_s,5)
        self.assertIsNone(agenda.proximo())

    def test_rejeita_lote_dividido_ou_fora_de_ordem(self):
        for bad in ([lote([(1,0,.5)]),lote([(1,1,.5)])],
                    [lote([(4,0,.5),(2,1,.5)])]):
            a = RelogioCausal(bad)
            with self.assertRaises(ValueError):
                while a.proximo() is not None:
                    pass

    def test_fim_de_entrada_nao_perde_retornos(self):
        agenda = RelogioCausal([])
        agenda.agendar(7, "ida")
        agenda.agendar(7, "retorno")
        self.assertEqual(set(agenda.proximo().internos),{"ida","retorno"})
        self.assertIsNone(agenda.proximo())

if __name__=="__main__":
    unittest.main()
