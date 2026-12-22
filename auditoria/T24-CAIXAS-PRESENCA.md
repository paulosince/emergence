# T24 · Caixas de presença (AABB) · resultado

**22/12/2026 · Executado. Paulo aprovou só o subescopo de contenção geométrica estática; o aceite integral segue em aberto (placar 23/70).** [Protocolo](PROTOCOLO-T24-AABB-PRESENCA.md) · [Execução no GitHub Actions 51043789538](https://github.com/paulosince/emergence/actions/runs/51043789538), revisão `2617a4a` · [Bancada Rust](benchmarks/t24.rs) · [Oráculo](benchmarks/t24-oraculo.py) · [Fluxo](../.github/workflows/t24-presenca.yml)

Os números abaixo foram lidos nos registros dos jobs. Os artefatos ficam no Actions (prazo de retenção padrão) e ainda não foram copiados para a branch, porque a rede desta sessão não alcança o armazenamento dos artefatos.

## 1. Eixo obrigatório: aprovado

Quatro jobs: x86 (Intel Xeon 6975P-C e AMD EPYC 9V74) e ARM (Neoverse-V3 e Neoverse-N2). 25 casos, 2.554 eventos.

| Exigência | Observado |
|---|---|
| Contenção | Toda caixa igual à menor caixa inteira que contém o corpo exato, e toda caixa de grupo igual à união exata do que resta, em todos os eventos |
| Zero falso negativo | Nenhum par que se toca ou é tangente ficou com caixas separadas (cada folha nova conferida contra todas as folhas vivas de outras unidades, distância exata em racionais) |
| Sem presença fantasma | Nenhuma caixa antes de nascer nem depois de podar ou desaparecer |
| Atualização local | Nenhuma escrita fora do corpo afetado e dos ancestrais. O mesmo evento custou 7 leituras e 5 escritas com 3 e com 400 unidades remotas |
| Capacidade | 4 recusas explícitas nos limites de i64, sem mutação; os eventos no limite exato foram aceitos |
| Invariâncias e permutação | Translação, reflexão e troca de eixos coincidem depois de desfeitas; eventos simultâneos independentes em duas ordens dão o mesmo estado |
| Reprodutibilidade | Traço release = traço com verificação de estouro; fontes, entradas, traços e verificações idênticos nos quatro jobs |
| Detecção de defeitos | Os três defeitos plantados foram reprovados: ponta omitida (caso 06, evento 1), raio da caixa arredondado para dentro (caso 05, evento 1), caixa de Uint eliminada que sobra (caso 01, evento 1) |

## 2. Caracterização (sem meta)

- **Falsos positivos:** de 1.551 pares candidatos, 867 se tocam; 44,1% são avisos à toa. O par segmento × segmento é o pior (104 candidatos, 8 tocam).
- **Folga das caixas** (volume da caixa ÷ volume do corpo; ponto flutuante só aqui): esferas 1,91 (= 6/π); segmentos de Upro mediana 41 (1,3 a 2.556); filopódios mediana 36 (1,3 a 73). Caixa alinhada aos eixos é muito folgada para segmento fino na diagonal.
- **Custo** (mediana por evento, 4 histórias de 3.000 eventos): Uint, Ustr e desaparecimento 0,16 a 0,40 µs; eventos de Upro 8,7 a 21,5 µs. O custo dos eventos de Upro vem sobretudo de refazer a caixa da Cpro, que lê todas as Upros dela; na bancada todas as Upros de uma história ficam numa Cpro só. Não é varredura global, mas cresce com o tamanho da Cpro.
- **Conversão para a grade (herança do T23, S-65):** de 1.000 distâncias físicas sorteadas a até ±200 pm de 50 µm, 273 mudam de relação ao arredondar ao múltiplo de 100 pm (144 separações e 129 sobreposições viram tangência). No exemplo do protocolo, 50 µm − 10 pm, 50 µm e 50 µm + 10 pm viram todos tangência. É limite da representação, não falha da caixa: a caixa conserva o candidato, mas o predicado na grade não recupera a relação original.

## 3. Limites declarados

- Presença conferida nos instantes de evento; o trecho de crescimento entra inteiro desde o início do avanço. Sem movimento de unidades (caso 08 não se aplica).
- O corpo da Ustr está dentro do território e não tem caixa própria.
- Direções sorteadas pela bancada; não implementam S-40.
- Segmentos da mesma Upro não são comparados entre si.
- Uint que desaparece não leva as Upros dela (destino não decidido).
- Poda e extensão simultâneas no mesmo ramo não foram geradas (sem regra).
- Execuções locais serviram só para depurar a bancada.

## 4. Revisão de Paulo (22/12/2026)

Aprovado: contenção geométrica estática. Em aberto até a rodada 2:
1. **Presença futura não é presença atual.** A bancada inclui o segmento inteiro no início do crescimento, também na referência. É preciso distinguir o envelope de busca da ocupação efetiva em cada instante.
2. **A grade ainda pode alterar a constituição.** 129 sobreposições viraram tangência; S-65 na grade suprimiria a ligação. A incerteza precisa ficar explícita antes da T27.
3. **Localidade demonstrada só em parte.** As unidades remotas eram Uints, não Upros da mesma Cpro; o verificador confere identidades escritas, não lidas.
4. **Rastreabilidade e simultaneidade.** O instante do evento não é usado; a permutação só compara o estado final; os artefatos brutos não estão no repositório.

## 5. Para decidir

- Desenho da rodada 2 (Paulo).
- S-51 × S-52: Uint de 15 µm e Ustr de 8 µm no mesmo centro se sobrepõem (antes da T27).
- Folga de segmentos finos e custo da Cpro são insumos para a T26 (índice), sem meta aqui.
