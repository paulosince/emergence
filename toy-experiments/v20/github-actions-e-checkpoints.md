# GitHub Actions na V20: quatro rodadas, validação e retomada

**Status: especificação para implementação.** A [bancada V19](https://github.com/paulosince/emergence/actions/runs/47373948656) comprovou uma retomada curta em outra VM nas quatro disposições. Não confundir esse piloto com o fluxo de produção descrito aqui. Ver também [evidências e decisões de eficiência](decisoes-eficiencia.md).

## 1. Quem executa o quê

O GitHub Actions agenda processos; **não faz parte da PCRT**. A matriz é uma lista de quatro entradas com a mesma revisão de código e o mesmo protocolo. Cada entrada inicia um processo Python próprio num executor Linux hospedado pelo GitHub. A linha da matriz não é um pedaço do cérebro e a quinta VM não é uma quinta disposição.

| Job científico | Disposição | Estado inicial | Percurso do nervo |
|---|---|---|---:|
| 1 | Planar | Instante zero, sem carregar outra disposição | 790 cubos |
| 2 | Planar encurtada | Instante zero, sem carregar outra disposição | 263 cubos |
| 3 | Volumétrica | Instante zero, sem carregar outra disposição | 790 cubos |
| 4 | Volumétrica encurtada | Instante zero, sem carregar outra disposição | 263 cubos |

- Usar imagem Linux padrão e revisão fixada. A referência do GitHub lista 4 vCPUs, 16 GB de RAM e 14 GB de armazenamento no executor Linux padrão de repositório público. Os quatro jobs são elegíveis para rodar em paralelo (`max-parallel: 4` no grupo, `fail-fast: false`), não há promessa de alocação no mesmo segundo. O teto de seis horas é por **job**, e o prazo interno precisa reservar margem para salvar e publicar, não esperá-lo expirar. Não contratar executores maiores. [Executores](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) · [Limites](https://docs.github.com/en/actions/reference/limits) · [Sintaxe de matriz](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax)
- No mesmo job, a malha é contínua entre Alciatore, Baiocchi, Kolodin, Coleman e Chaconne, com tempos definidos pelo protocolo e intervalos iguais dentro de cada condição. Uma falha não cancela as demais disposições. O relatório de campanha precisa distinguir êxito por disposição, falha recuperável e falha sem estado válido.
- Não há necessidade de manter Mac ou sessão da Claudinha abertos. É ganho de **paralelismo entre rodadas**, não redução do tempo por incidência. Com quatro tempos iguais e sem fila, a campanha leva perto do tempo de uma rodada, não da soma das quatro.

## 2. A quinta VM verifica; não roda outra campanha

1. Escolher uma disposição de referência por campanha, com critério conhecido (por exemplo, alternar), sem escolher depois de ver qual resultado ficou bonito.
2. A original segue do instante zero e produz o checkpoint **A**, idealmente logo depois de uma poda e num estado com incidências ativas. Continua sem restaurar A e registra o trecho **A → B** e o estado B. Se o limite pós-poda estiver sem eventos, escolher um ponto maduro com fila e janelas preenchidas para testar esses casos também.
3. Assim que o pacote A e a referência A → B estiverem disponíveis, um job separado reserva a quinta VM e restaura A. Ele executa **só A → B**, com o mesmo código e entradas. Não usa o log como entrada nem antecede as quatro rodadas. Não cancela as originais se divergir. No máximo, cinco jobs científicos/de validação se sobrepõem nessa fase; a quinta pode entrar em fila.
4. Antes de avançar, validar a igualdade do estado restaurado em A. Durante o trecho, comparar a ordem das entregas, integrações, disparos, podas e mudanças de relações, com IDs estáveis. Ao final, comparar estado e topologia em B. Excluir da igualdade campos como tempo de máquina e caminho local, e preservar a ordem da fila em empates. Dois arquivos iguais gerados sem restaurar não testam a leitura. Uma igualdade de totais também não basta.
5. Se divergir, registrar **primeiro evento divergente**, campo, disposição, código, checkpoint e época. Não descartar o resultado contínuo só por um defeito do leitor. A prova vale para os pontos e situações testados; aprofundar com outros checkpoints, sobretudo fila com empates, incidência em trânsito e estado após poda. Não prometer retomada universal.

**Importante para o YAML:** um job com `needs` não inicia até suas dependências terminarem; não dispara ao aparecer um arquivo local. Para a primeira versão, é aceitável fazer a verificação depois da original usando os artefatos A e A → B. Para antecipá-la durante a campanha, é preciso um disparo explícito depois de publicar ambos, ou um coordenador que detecte a publicação. Validar esse caminho antes de declarar que a quinta entra automaticamente enquanto as outras rodam. Não criar polling permanente nem exigir um coordenador pago.

## 3. O que é o checkpoint

É uma fotografia **consistente, no instante simulado T**, não uma lista de tudo que já ocorreu. No limite seguro de um bloco, o computador pode levar segundos para gravar, mas nenhum evento avança no relógio simulado. A PCRT já agrupa o estado em arrays: gravar o lote, não pedir para cada Uint abrir seu arquivo. Começar com o formato de retomada existente, sem tornar SQL ou JSON texto obrigatório.

| Bloco | O que deve sobreviver |
|---|---|
| Malha | IDs, coordenadas, propriedades das Uints/Upros/Ustr, territórios, famílias e ramos, pesos, estabilidade, marcas, podas e informações para índices. |
| Em trânsito | Cada percurso agendado: ID da emissão e do percurso, origem, ramo, destino, amplitude, saída e chegada prevista. No estado atual há chegada agendada; para calcular o progresso exato do percurso, registrar a saída de forma explícita em vez de recomputá-la a partir de um atraso que pode ter mudado. |
| Chegadas nas Uints | Buffers com IDs, amplitudes e tempos, elegibilidade na janela, refratariedade, integrações e disparos pendentes. Não chamar um buffer de «histórico completo». |
| Continuidade | Ordem e prioridades da fila, relógios, número da apresentação, obra e posição exata, estado dos filtros da cóclea e da borda, contadores e próximo ID. Se reconstruir um índice na leitura, não reinserir unidades já podadas. |
| Proveniência | Versão do formato, commit, disposição e condição, parâmetros, hash de geometria inicial se aplicável e dos estímulos, tipos/dimensões, sequência e checksum. Posição na trilha científica confirmada. |

Uma lista de Uints/Upros e posição na obra reconstrói **a topologia**, não o instante completo. Duas malhas iguais podem ter filas diferentes. Ex.: em T, uma emissão já saiu e só chega em T+2 ms. Ao abrir o checkpoint, o próximo evento precisa continuar sendo essa chegada, com o mesmo ID e a mesma ordem relativa.

## 4. Do disco da VM ao checkpoint que realmente permite recuperação

- **Local:** escrever em arquivo temporário, terminar e verificar a escrita, então substituir o estado local atual. Não sobrescrever o único checkpoint válido antes de confirmar o novo. Salvar em fronteiras de bloco; escolher a frequência com medidas de RAM, bytes, segundos de pausa, segundos de envio e máximo de trabalho que aceitamos recalcular.
- **Fora da VM:** publicar cada checkpoint recuperável como artefato imutável com ID claro (campanha, disposição, sequência e versão). Guardar o ID do run, nome/ID do artefato e checksum. Manter o último e pelo menos o anterior válido, com retenção definida. Não colocar checkpoints grandes, segredos nem dados inadequados para distribuição pública no git. Em um repositório público, tratar artefatos como acessíveis a quem tem acesso de leitura. Se a publicação falhar, o novo checkpoint ainda é **só local**.
- **Risco a resolver no workflow:** configurar `upload-artifact` só depois do passo longo não protege de uma VM que some durante esse passo. Antes de prometer recuperação de queda abrupta, demonstrar publicação intermediária por um mecanismo suportado. Uma opção conservadora é quebrar a execução em fatias de tempo com gravação e upload entre elas, **depois** de provar equivalência dos limites/retomadas para não perder a referência contínua. O trecho de controle da original precisa ter uma versão realmente contínua para comparar. O prazo interno deve permitir sair com estado salvo e concluir o upload antes do limite do job. Um `if: always()` não é garantia se o executor já morreu.
- **Recuperar:** em outra VM, localizar o último artefato confirmado **daquela** disposição/condição; verificar manifesto e hash antes de carregar; baixar explicitamente da execução correta (entre workflows/runs, o download precisa de identificador e token com permissão de leitura). Depois retomar do mesmo bloco e publicar novo resultado. Não usar o comando genérico de rerun como sinônimo de restaurar estado: sem fornecer o checkpoint, ele pode começar do zero. Se o mais recente falhar, testar o anterior. Se não houver nenhum válido, repetir só a disposição afetada e explicar o motivo. [Artefatos](https://docs.github.com/en/actions/tutorials/store-and-share-data) · [Metadados de artefatos](https://docs.github.com/en/rest/actions/artifacts)

## 5. Trilha científica não é arquivo de recuperação

A trilha responde o que **já aconteceu** (emissões, percursos, integrações e recusas com IDs); o checkpoint responde **como continuar** sem refazer o passado. São dois registros lógicos; a trilha pode ser quebrada em arquivos por lote. Guardar no manifesto do checkpoint até onde a trilha está confirmada. Se cair, reconciliar pelo número de sequência: preservar o prefixo confirmado, refazer o intervalo que faltou e não duplicar as linhas que reaparecerem. Se o registro temporal for amostral, documentar cobertura e quais perguntas ele não consegue responder.

**Aceite de engenharia:** simular queda depois de publicar A, demonstrar que outra VM localiza e valida A sem depender do disco antigo, retomar e bater com o trecho contínuo até B. Demonstrar também falha no upload e escolha do checkpoint anterior. Medir tamanho, retenção e tempo do caminho completo. Só então chamar o fluxo de «retomável no GitHub Actions». 
