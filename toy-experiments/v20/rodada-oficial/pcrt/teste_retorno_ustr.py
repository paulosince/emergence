"""Verificações do contrato do relógio e do campo; valores só do teste."""
import unittest

from canal_ustr import CanalUstr, Contato
from campo_ponta import IndicePortas, PortaAtlas, PulsoPonta
from estado_ustr import ParametrosCaptacao
from leitura_setores import Exposicao, LeituraSetores
from pos_cpro import PosCpro
from relogio_causal import RelogioCausal
from retorno_ustr import RetornoUstr


class Contrato(unittest.TestCase):
    def montar(self, *, preparar=True, mover=False, remover=False):
        agenda = RelogioCausal([])
        rede = CanalUstr(agenda, [Contato(1, 0, 2, 0, .25)])
        p = ParametrosCaptacao(1., 5., .01, .01, .6)
        campo = IndicePortas(alcance_mm=.06)
        campo.posicionar(PortaAtlas(2, 0, (0, 0, 0)))
        retorno = RetornoUstr(agenda, localizar_porta=campo.localizar, alcance_mm=.04,
                             duracao_s=.50, resposta_do_setor=lambda l: (.25, l.modulacao),
                             resposta_do_meio=lambda idade,d,a: a*(1-d/.04) if idade > d else 0.)
        pcr = PosCpro(agenda, campo, LeituraSetores({(2, 0):p}),
                      resposta_do_meio=lambda *_: None, retorno=retorno)

        def passo():
            return pcr.resolver(agenda.proximo(), resolver_pontas=lambda _: ())

        agenda.agendar(1., Exposicao(2, 0, 3.) if preparar else object())
        passo()
        rede.emitir(1, 0, (1.,))
        passo()
        if mover:
            campo.posicionar(PortaAtlas(2, 0, (.12, 0, 0)))
        if remover:
            campo.remover(2, 0)
        return agenda, pcr, retorno, passo

    def test_atraso_espaco_expiracao_sem_eco(self):
        a, p, campo, passo = self.montar(mover=True)
        self.assertEqual(campo.ler((.12, 0, 0)), 0)
        self.assertEqual(passo(), ())  # ativação não retorna leitura de ida
        self.assertEqual(campo.ler((.12, 0, 0)), 0)
        a.agendar(1.75, object())
        self.assertEqual(passo(), ())
        self.assertGreater(campo.ler((.12, 0, 0)), campo.ler((.14, 0, 0)))
        self.assertGreater(campo.ler((.14, 0, 0)), 0)
        self.assertEqual(campo.ler((0, 0, 0)), 0)
        a.agendar(2., object())
        passo()
        self.assertEqual(campo.ler((.12, 0, 0)), 0)
        self.assertIsNone(a.proximo())
        self.assertEqual(p.contagem()["retornos_emitidos"], 1)

    def test_sem_suporte_local_nao_agenda(self):
        a, p, _, _ = self.montar(preparar=False)
        self.assertIsNone(a.proximo())
        self.assertEqual(p.contagem()["retornos_agendados"], 0)

    def test_remover_porta_impede_liberacao(self):
        _, p, campo, passo = self.montar(remover=True)
        self.assertEqual(passo(), ())
        self.assertEqual(campo.ler((0, 0, 0)), 0)
        self.assertEqual(p.contagem()["retornos_sem_porta"], 1)

    def test_dose_na_ponta_vai_pelo_contato_sem_retransmissao_ou_rota(self):
        a = RelogioCausal([])
        rede = CanalUstr(a, [Contato(1, 0, 2, 0, .25)])
        p = ParametrosCaptacao(1., 5., .01, .01, .6)
        campo = IndicePortas(alcance_mm=.02)
        campo.posicionar(PortaAtlas(1, 0, (0, 0, 0)))
        campo.posicionar(PortaAtlas(2, 0, (.12, 0, 0)))
        retorno = RetornoUstr(a, localizar_porta=campo.localizar, alcance_mm=.04,
                             duracao_s=.50, resposta_do_setor=lambda l: (.25, l.modulacao),
                             resposta_do_meio=lambda idade,d,amp: amp if idade > d else 0.)
        pcr = PosCpro(a, campo, LeituraSetores({(1, 0):p,(2, 0):p}),
                      resposta_do_meio=lambda _,mag: (.125,mag), retorno=retorno,
                      ida=(rede,lambda dose: dose))
        a.agendar(1., Exposicao(2, 0, 3.))
        pcr.resolver(a.proximo(), resolver_pontas=lambda _: [PulsoPonta(1., (0, 0, 0), 1.)])
        for t in (1.125, 1.375, 1.625):
            lote = a.proximo()
            self.assertEqual(lote.tempo_s, t)
            pcr.resolver(lote, resolver_pontas=lambda _: ())
        self.assertIsNone(a.proximo())
        a.agendar(1.75, object())
        pcr.resolver(a.proximo(), resolver_pontas=lambda _: ())
        self.assertEqual(retorno.ler((0, 0, 0)), 0)
        self.assertGreater(retorno.ler((.125, 0, 0)), 0)
        self.assertEqual(pcr.contagem()["doses_enviadas_pelo_contato"], 1)
        self.assertEqual(pcr.contagem()["retornos_emitidos"], 1)
