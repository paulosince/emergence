# T02 · Rastreabilidade das regras constitutivas
     
**Estado: em validação.** A regra da referência antiga, o contrato acordado e a escolha de engenharia não se substituem. Evidência do T03 não valida a neurobiologia nem a implementação futura.

## Entrada, integração e emissão

| Regra | Proveniência e classe | Evidência disponível / limite |
|---|---|---|
| Preservar identidade, origem, instante e magnitude de cada incidência | [Contrato de refatoração, imperativos e T03–T06](https://github.com/paulosince/emergence/blob/auditoria/arquitetura-v20/PLANO-TESTES-REFATORACAO.md); requisito constitutivo do programa | O T03 registra esses campos no caso da V19 e identidade/tempo/posição por ponto na V20.4. Os dois recortes não são o mesmo motor. |
| Integração de contribuições temporárias | Contrato, T07–T09; regra do modelo, não uma duração biológica medida | A V19 aplicava janelas discreta rápida/lenta e pesos históricos. Não herdar duração, ponderação ou precisão numérica por aparência de equivalência. |
| Limiar estrito | Contrato, T10; decisão científica acordada | [V19 histórica](https://github.com/paulosince/emergence/actions/runs/49417419775/artifacts/16819663771) disparou exatamente no limiar. O valor 1,5 é parâmetro histórico, não parâmetro fixado para a nova implementação. Caso diferencial aberto em T05/T10. |
| Consumo da integração | Contrato, T11/T17; exige explicitar consumo integral no caso discutido e impedir segunda subtração | Rastrear por contribuição, não por soma final. A representação e a política geral de consumo ainda não recebem aprovação por este documento. |
| Refratariedade impede emissão, não integração | Contrato, T12/T13; regra do modelo | V19 guardava chegadas antes da checagem refratária; isso não demonstra que sua contabilização coincide com a do novo motor. |
| Emitir no fim da refratariedade se ainda acima, mesmo sem chegada nova | Contrato, T14/T15; decisão de Paulo | Na [fonte histórica](https://github.com/paulosince/emergence/blob/2d488e6478a493afd886cb52baa99dda61c6a4f5/toy-experiments/v19/motor/sdom_c.py#L732-L865), a avaliação ocorre ao tratar chegadas e não há evento próprio para reavaliar no fim. A [V19 foi executada no caso de fronteira](https://github.com/paulosince/emergence/actions/runs/49442345210): não houve disparo sem chegada nova. A [bancada do contrato](https://github.com/paulosince/emergence/actions/runs/49466835799) fez a reavaliação; o núcleo integrado não foi certificado. |
| Resolver conjuntamente eventos do mesmo instante simulado | Contrato, T09/T16; requisito de causalidade. Representar agenda e ciclo em código é engenharia | A [convenção dos primeiros casos](UINT-CONTRATO-DE-FRONTEIRA.md) explicita intervalos semiabertos, consumo do vivo e julgamento da soma após o conjunto de alterações do instante. Não é um efeito observado na NB. |
| Preservar tempo de percorrimento causal e não fundir origens | Contrato, T18–T23, mecanismo distinto da organização dos runners | Testar física, quantização e relógio de execução separadamente; simultaneidade binaural é sobre o mesmo tempo simulado, não sobre dois jobs terminarem no mesmo horário. |

## V20: crescimento, mediação local e observação

| Regra ou hipótese | Proveniência e classe | O que não se pode concluir |
|---|---|---|
| Ustr pode constituir Uint sem progenitora separada | [Decisão funcional de 8/12](https://github.com/paulosince/emergence/blob/e85c0aa3294288f42a9c76b6ac805dee8c39171e/toy-experiments/v20/USTr-UINT-ORIGEM-FUNCIONAL.md): abstração científica do modelo, inspirada em funções locais | Ustr não é astrócito, Uint não é neurônio; o estado de criação não demonstra neurogênese, transmissão nem seleção de alvo. |
| Observação de campo/contato e eventual guiamento por Ustr | [Piloto V20.3](https://github.com/paulosince/emergence/blob/46203e7df6062509021a88aa760582b6f8276202/toy-experiments/v20/controles/v203-auditivo/README.md): hipótese instrumental. Há fontes neurobiológicas distintas para o que inspira o mecanismo; não transplantar números da bancada | Detecção de ITS não é contato, aceite ou conexão; o piloto não registrou chegadas à Uint. A eficácia do guiamento continua aberta. |
| Ocupação e não penetração no corredor Cpro | Regra de modelo demonstrada apenas no recorte de crescimento; grade, corredor atlas e checagens são escolhas instrumentais | O T03 reproduz a topologia observada até a boca e o bloqueio de nascimento. Corredores disjuntos não provam integração além da boca. |
| Estado comum para a investigação binaural e comprovação por chegada funcional | [Protocolo oficial](https://github.com/paulosince/emergence/blob/e85c0aa3294288f42a9c76b6ac805dee8c39171e/toy-experiments/v20/PLANO-RODADA-COMPLETA.md#o-que-medir-e-condi%C3%A7%C3%A3o-para-iniciar-as-vms): decisão experimental do programa | Nenhum dos casos pequenos demonstra integração binaural. O protocolo não autoriza iniciar a campanha. |
| IDs e replay pertencem ao observador | Contrato e protocolo; separação de responsabilidades | Posições animadas/interpoladas, cadastros e relógio de interface não são mecanismos do motor. |

**Lacunas para fechar T02:** confirmar a origem dos parâmetros constitutivos do novo núcleo (com fonte quando forem uma transposição da NB); distinguir convenção de fixture e regras canônicas de consumo e fronteiras; vincular cada regra à revisão correspondente e a uma evidência que a possa distinguir da alternativa. Não tratar parâmetros instrumentais documentados como medições biológicas.

## Próximo recorte do inventário

Para cada regra que entrar no núcleo integrado, documentar: quem a fixou ou qual estudo a motiva, o que efetivamente se observou, a menor propriedade funcional que se quer preservar, transposições e diferenças, e um caso que a distingue de pelo menos uma alternativa. Priorizar **duração da contribuição**, **validade de pistas locais (ITS e glutamato)**, **mecanismo de aceite sem pareamento por ID** e **confiança/estabilidade e poda**. A evidência histórica de comportamento não entra nessa lista como se fosse evidência biológica. Valores de duração e geometria das pequenas bancadas são explicitamente instrumentais.
