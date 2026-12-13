"""Verifica a fronteira física; nenhuma regra de compatibilidade é simulada."""
import unittest
from relogio_causal import RelogioCausal
from canal_ustr import CanalUstr, Contato, Recepcao

def ida_volta(a,b,c):
    agenda=RelogioCausal([])
    campo=CanalUstr(agenda,[Contato(a,0,b,3,.5), Contato(b,2,c,1,1.)])
    agenda.agendar(1.,("entrada local",))
    agenda.proximo()
    assert campo.emitir(a,9,(.75,))==0
    assert campo.emitir(a,0,(.75,))==1
    pac=agenda.proximo()
    assert pac.internos==(Recepcao(b,3,(.75,)),)
    assert agenda.proximo() is None          # ida não cria resposta sozinha
    campo.emitir(b,3,(.125,))                # estímulo do contrato, não regra de PCRT
    volta=agenda.proximo()
    assert volta.internos==(Recepcao(a,0,(.125,)),)
    assert agenda.proximo() is None          # porta b2 e corpo c não receberam
    return pac.tempo_s, pac.internos[0].sinal, volta.tempo_s, volta.internos[0].sinal

class Canal(unittest.TestCase):
    def test_tempo_e_porta_reais(self):
        self.assertEqual(ida_volta(0,1,2),(1.5,(.75,),2.,(.125,)))

    def test_rotulo_de_auditoria_nao_esta_na_amostra(self):
        self.assertEqual(ida_volta(0,1,2),ida_volta(909,5,17))

    def test_contato_requer_tempo_nao_nulo(self):
        with self.assertRaises(ValueError):
            CanalUstr(RelogioCausal([]),[Contato(0,0,1,0,0.)])

if __name__=="__main__":
    unittest.main()
