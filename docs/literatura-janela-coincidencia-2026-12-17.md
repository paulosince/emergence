# Literatura neurobiológica: janela de coincidência na plasticidade (17/12/2026)

**Contexto.** Decisão do responsável de 17/12/2026: as marcas de plasticidade são contagens regressivas inteiras de ticks. A rede de Ustr obtém a contagem das Upros, acompanha o decaimento e a entrega à Uint já atualizada, como se a Uint a recebesse diretamente das Upros. Assim, a única regra que resta é a **janela do "juntos"**. O responsável pediu que essa janela seja buscada pelo método: observar a neurobiologia antes de decidir.

## Fontes

| Fonte | Leitura | Janela medida |
|---|---|---|
| Bi e Poo (1998), *J Neurosci* 18: 10464. [PMC6793365](https://pmc.ncbi.nlm.nih.gov/articles/PMC6793365) | parcial (~45%: resumo, Métodos, Resultados, início da Discussão) | **Rato, cultura de hipocampo, temperatura ambiente.** Potenciação quando o disparo pós-sináptico ocorre até **20 ms depois** da entrada: +48,4 ± 9,9%, n=14. Depressão quando ocorre até **20 ms antes**: −18,0 ± 3,2%, n=12. "outside the 40 msec window, synaptic modification was essentially absent". Transição de ~5 ms em torno de 0. Depende de NMDAR. Potenciação sobretudo em sinapses fracas (<500 pA). Nenhuma mudança em alvos GABAérgicos. |
| Testa-Silva et al. (2010), *Front Synaptic Neurosci* 2: 12. [Link](https://www.frontiersin.org/articles/10.3389/fnsyn.2010.00012/full) | parcial | **Humano, hipocampo** (cirurgia de epilepsia, 20 a 66 anos). Potenciação de **−80 a +10 ms**; depressão de **−80 a −130 ms**. "the sign of plasticity does not sharply switch around 0-ms timing". n pequeno (1 a 4 por subgrupo). |
| Verhoog et al. (2013), *J Neurosci* 33: 17197. [PMC6618441](https://pmc.ncbi.nlm.nih.gov/articles/PMC6618441) | parcial | **Humano, neocórtex temporal** (31 pacientes, 18 a 65 anos). A potenciação se estende até **−100 ms** (disparo antes da entrada) e até +5 ms. Depressão acima de **+8 ms** (troca de sinal em ~+7 ms). Regras "reversed" em relação ao roedor juvenil. Depende de NMDAR; a inversão é atribuída a canais de Ca²⁺ tipo L dendríticos. |
| Butts, Kanold e Shatz (2007), *PLoS Biol* 5: e61. [Link](https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.0050061) | parcial (Resultados até a Fig. 6) | **Rato, desenvolvimento, sinapses retina→tálamo**, em salvas de 1 s. Salvas sobrepostas: +21,3 ± 5,1% (n=7). Latências entre 0 e ±1.000 ms dão efeito intermediário. Salvas sem sobreposição: −5,9 ± 1,4% (n=13). É uma janela de **cerca de 1 s**, comparada pelos autores a ~10 ms no STDP. |
| Bittner et al. (2017), *Science* 357: 1033. [PDF](https://www.its.caltech.edu/~jkenny/nb250c/papers/Bittner-2017.pdf) | trechos do texto extraído do PDF (seção da Fig. 3) | **Camundongo in vivo, CA1 (BTSP).** Potenciação significativa até **~4 s** com a entrada antes do evento (τ = 1,31 ± 0,22 s, n=42) e **>2 s** com a entrada depois (τ = 0,69 ± 0,11 s, n=20). Janela assimétrica. Cinco pareamentos, às vezes um só. Os autores a descrevem como "notably different from Hebbian plasticity", porque é disparada por um sinal instrutivo (platô dendrítico). |
| Kleindienst et al. (2011), *Neuron* 72: 1012 | **não lido** (acesso bloqueado) | Agrupamento de entradas co-ativas vizinhas em dendritos em desenvolvimento. Seria o análogo mais próximo de coincidência **entre entradas**; a janela não foi verificada. |

## Síntese

1. **Não existe uma janela neurobiológica única.** As janelas medidas vão de ~20 ms (roedor, cultura) a ~100 ms (humano, córtex), ~1 s (desenvolvimento) e alguns segundos (BTSP). Variam com espécie, região, idade, tipo celular, temperatura e mecanismo.
2. **Em humanos a janela é mais larga que no roedor**, e as regras de sinal podem ser invertidas (Verhoog). Os dados vêm de tecido cirúrgico e têm n pequeno.
3. **A janela não é um corte binário.** O efeito diminui gradualmente com a distância no tempo (exponencial em Bittner; transição em Bi e Poo).
4. **A janela é assimétrica: a ordem importa** (quem veio antes).
5. **Tudo isso mede mudança de força em sinapses já existentes, não aceite de uma ligação nova.** Não encontrei medida de janela de coincidência para **formação** de sinapse. O trabalho mais próximo (Kleindienst) não foi lido.

## Pontos para decisão do responsável

- **Qual coincidência o aceite verifica.** Entre o disparo de origem e a atividade da Uint (pré–pós, como no STDP)? Ou entre as origens das Upros que convergem (pré–pré, como no agrupamento de entradas)? A referência neurobiológica muda conforme a resposta.
- **Qual escala tomar como referência funcional:** milissegundos (STDP), ~1 s (refinamento no desenvolvimento) ou segundos (BTSP).
- **Aceite binário contra efeito gradual.** A neurobiologia é gradual. Se o aceite for binário, a diferença deve ser declarada.
- **Ordem.** A janela pode ser simétrica ou assimétrica; a neurobiologia é assimétrica.
- **Restrição de implementação:** a janela, em ticks, não pode exceder a vida da marca (por exemplo, 20 ticks).
