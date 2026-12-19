# Velocidade de propagação na rede de Ustr — modelo neurobiológico (19/12/2026)

Item 3 da checklist. Análogo usado (inferência nossa, não decidida): o sinal na rede de Ustr ↔ ondas de cálcio entre
astrócitos. Não há demonstração de que ondas de cálcio guiem axônios; a equivalência é proposta.

| Estudo (leitura) | Preparação | Velocidade | Alcance e forma |
|---|---|---|---|
| Kuga et al. 2011, *J. Neurosci.* 31:2607, PMC6623677 (integral, exceto final das referências) | hipocampo, camundongo anestesiado, in vivo | **61 ± 22 µm/s** (38 eventos, 8 camundongos) | **Regenerativa, de célula em célula** ("regenerative waves that propagated from cell to cell"); recruta praticamente todos os astrócitos do campo de ~500 × 500 µm; provável CA1 inteira (10 eventos, 3 camundongos). Precisa de junções comunicantes e receptor de ATP; abolida por tetrodotoxina. ~0,3 eventos/min em 33% dos animais |
| Hoogland et al. 2009, *PNAS* 106:3496, PMC2651231 (integral) | cerebelo, rato e camundongo anestesiados, in vivo | 4–11 µm/s, **cai ~60% aos 40 µm** | Difusiva, de um ponto (purina); diâmetro ~50 µm; refratária: 5º pulso de ATP a 20 s dá 23% do 1º |
| Newman 2001, *J. Neurosci.* 21:2215, PMC2409971 (~45% verbatim, resumo integral) | retina isolada | cálcio 28 µm/s; ATP 41 µm/s | Raio ~85 µm em 9,5 s; astrócitos por mensageiro interno (junções), Müller por ATP |
| Fujii, Maekawa e Morita 2017, *Sci. Rep.* 7:13115, PMC5640625 (~38% verbatim) | cultura de astrócitos corticais | proximal (junções) 22,6 ± 2,9 µm/s; distal (ATP) 9,3 ± 1,6 µm/s | Raios 65 µm (proximal) e 201 µm (distal) |
| Kang e Othmer 2009 (revisão de modelos) | — | não lido (erro 503) | — |

Inferências (confiança média):
- Só a forma **regenerativa** (revezamento de célula em célula, Kuga) mantém velocidade ao longo da distância; as
  difusivas desaceleram e morrem em dezenas a centenas de µm. Para uma rede que leva o sinal até onde for preciso e
  volta (S-11), o análogo é a regenerativa: ~60 µm/s.
- Comparação com o crescimento: 60 µm/s é ~4.500 vezes a velocidade basal da Upro (0,8 µm/min). Ida e volta de 1 mm
  levaria ~33 s, enquanto a Upro leva ~21 h para avançar 1 mm na basal. A distância chega muito antes de a ponta
  se mover de forma relevante.
- Ressalva: Kuga mediu sob anestesia; a atividade espontânea existe só em um terço dos animais.

### Nota de cálculo de 19/12

Os 60 µm/s são o valor nominal escolhido para a simulação. Arredondar a duração de cada unidade para 1.667 ticks dá cerca de 59,988 µm/s. Com 1 mm em cada sentido, o trânsito ideal de 33,333… s passa a 33,340 s. A diferença de aproximadamente 6,67 ms não permite concluir que o guiamento preserve todas as decisões. [Cálculo e hipóteses](settings-calculos.md#propagação).
