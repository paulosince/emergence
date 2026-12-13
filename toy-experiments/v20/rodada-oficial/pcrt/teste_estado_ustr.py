"""Testes de contrato; números instrumentais sem uso na PCRT de produção."""
import unittest
from math import exp

from estado_ustr import EstadoSetor, ParametrosCaptacao


def setor():
    return EstadoSetor(ParametrosCaptacao(1., 5., .01, .01, .60))


class Captacao(unittest.TestCase):
    def test_mesma_energia_e_amplitude_instantanea_historia_diferente(self):
        recente, remota = setor(), setor()
        recente.resolver(0., local=(1.,))
        remota.resolver(0., local=(3.,))
        recente.resolver(3., local=(3.,))
        remota.resolver(3., local=(1.,))
        a, b = (s.resolver(4., rede=(2.,)) for s in (recente, remota))
        self.assertEqual(a.atividade_rede, b.atividade_rede)
        self.assertEqual(a.contraste_rede, b.contraste_rede)
        self.assertLess(a.distancia, b.distancia)
        # Distância diferente não implica que algum caso passou pelo limiar.
        self.assertEqual((a.modulacao, b.modulacao), (0., 0.))

    def test_contraste_pode_diferir_com_mesma_exposicao_e_leitura_lenta(self):
        a, b = setor(), setor()
        x,y,z = (exp(-dt / 5.) for dt in (3., 2., 1.))
        deslocamento = (z-y, x-z, y-x)  # soma e projeção sobre a leitura lenta iguais
        for t, d in enumerate(deslocamento):
            a.resolver(float(t), local=(1.,))
            b.resolver(float(t), local=(1.+d,))
        u,v = (s.resolver(3., rede=(2.,)) for s in (a,b))
        self.assertAlmostEqual(u.atividade_local, v.atividade_local, places=14)
        self.assertNotAlmostEqual(u.contraste_local,v.contraste_local,places=10)
        self.assertEqual(u.atividade_rede,v.atividade_rede)

    def test_historia_da_rede_influi_com_a_mesma_chegada_atual(self):
        a, b = setor(), setor()
        a.resolver(0., local=(3.,))
        b.resolver(0., local=(3.,), rede=(12.,))
        x, y = (s.resolver(1., rede=(1.,)) for s in (a, b))
        self.assertEqual(x.contraste_local, y.contraste_local)
        self.assertGreater(y.modulacao, x.modulacao)

    def test_nao_reage_sem_chegada_ou_suporte_anterior(self):
        s = setor()
        self.assertEqual(s.resolver(1., local=(3.,), rede=(1.,)).modulacao, 0.)
        self.assertEqual(s.resolver(1.1).motivo, "sem_chegada")
        self.assertEqual(s.resolver(100., rede=(1.,)).motivo, "sem_suporte_acima_do_piso")

    def test_ordem_dentro_do_lote_nao_conta(self):
        a, b = setor(), setor()
        doses = [2., .3, 1.e-15]
        a.resolver(1., local=doses)
        b.resolver(1., local=reversed(doses))
        self.assertEqual(a.resolver(2., rede=doses), b.resolver(2., rede=reversed(doses)))

    def test_erro_nao_atualiza_estado_ou_tempo(self):
        a, b = setor(), setor()
        with self.assertRaises(ValueError):
            a.resolver(1., local=(-1.,))
        self.assertEqual(a.resolver(1., local=(1.,)), b.resolver(1., local=(1.,)))
        with self.assertRaises(ValueError):
            a.resolver(1., local=(1.,))

    def test_nenhum_parametro_implicito(self):
        with self.assertRaises(TypeError):
            EstadoSetor()
        with self.assertRaises(ValueError):
            ParametrosCaptacao(2., 1., .1, .1, .5)


if __name__ == "__main__":
    unittest.main()
