"""Ouvidoria causal da fronteira pós-Cpro: boca ≠ ponta ≠ dose ≠ retorno."""
from collections import Counter, defaultdict
from math import fsum, isfinite
from dataclasses import replace

from campo_ponta import DoseEmVoo
from percorrer_cpro import BOCA, PONTA, SEM_UPRO, SIMULTANEO


class PosCpro:
    def __init__(self, agenda, campo, setores, *, resposta_do_meio, retorno=None, ida=None):
        self._agenda, self._campo, self._setores = agenda, campo, setores
        self._meio = resposta_do_meio
        self._contagem = Counter()
        self._retorno = retorno
        # Par (canal físico, conversão local), explicitamente escolhido pela rodada.
        self._ida = ida

    def contagem(self):
        return dict(self._contagem)

    def resolver(self, instante, *, resolver_pontas):
        """Interliga os contratos sem converter boca em emissão automática.

        resolver_pontas(instante) é fornecido pela condução no trajeto vivo,
        com o lote de fronteira e os eventos internos disponíveis. Retorna
        somente pulsos que já alcançaram fisicamente uma ponta naquele lote.
        O adaptador não resolve condução pós-Cpro, colisões ou crescimento.
        """
        if instante.tempo_s != self._agenda.agora_s:
            raise ValueError("Instante fora do relógio compartilhado")
        if self._retorno is not None:
            emitidas, ausentes = self._retorno.ativar(instante)
            self._contagem["retornos_emitidos"] += emitidas
            self._contagem["retornos_sem_porta"] += ausentes
        if instante.incidencias is not None:
            for tipo in instante.incidencias["tipo"]:
                key = {BOCA:"boca", PONTA:"ponta_no_feixe", SEM_UPRO:"sem_upro",
                       SIMULTANEO:"empate_no_feixe"}.get(tipo)
                if key is None:
                    raise ValueError("Classificação intrafeixe desconhecida")
                self._contagem[key] += 1
        internos = []
        captadas = defaultdict(list)
        for e in instante.internos:
            if isinstance(e, DoseEmVoo):
                dose = self._campo.receber(e)
                if dose is None:
                    self._contagem["porta_mudou_antes_da_captacao"] += 1
                else:
                    self._contagem["dose_captada"] += 1
                    internos.append(dose)
                    if self._ida is not None:
                        captadas[(dose.corpo, dose.porta)].append(dose.dose)
            else:
                internos.append(e)
        for pulso in resolver_pontas(instante):
            self._contagem["pulso_emitido_em_ponta_real"] += 1
            q = self._campo.agendar_captacao(self._agenda, pulso, resposta_do_meio=self._meio)
            self._contagem["portas_no_alcance"] += q.portas_no_alcance
            self._contagem["doses_agendadas"] += q.doses_agendadas
            if not q.portas_no_alcance:
                self._contagem["pulsos_sem_porta_no_alcance"] += 1
        observacoes = self._setores.resolver_instante(replace(instante, internos=tuple(internos)))
        if self._ida is not None:
            canal, transduzir = self._ida
            for (corpo, porta), doses in sorted(captadas.items()):
                amostra = transduzir(fsum(doses))
                if amostra is None:
                    continue
                if not (isfinite(amostra) and amostra > 0):
                    raise ValueError("A transdução local exige dose positiva")
                self._contagem["doses_enviadas_pelo_contato"] += canal.emitir(corpo, porta, (amostra,))
        if self._retorno is not None:
            self._contagem["retornos_agendados"] += self._retorno.registrar(observacoes)
        return observacoes
