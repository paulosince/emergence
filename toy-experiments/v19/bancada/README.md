# Bancada de engenharia da V19
Esta bancada não altera as regras do Sdom nem substitui uma rodada da campanha
de especificidade. Ela usa a mesma gravação e correções em quatro disposições
existentes: faixa790, faixa263, compacta263, compacta790. Cada job tem dados
privativos e começa zerado. Nenhuma configuração é inferida de uma anterior.

## GitHub Actions
O push que altera a bancada no ramo clara/v19-bancada dispara o workflow
V19 • bancada CPU. Não altera main, Pages ou claude/v19. Há quatro jobs de
partida, e quatro de retomada em VMs novas após os primeiros terminarem.
Cada par partida/retomada é independente: um job lento não bloqueia
a retomada das outras geometrias.
O disparo manual pelo botão Run workflow depende de o workflow também estar
na branch padrão do GitHub. Não é necessário integrar para validar por push.

Cada partida faz um ensaio contínuo de 15 s de áudio e um segundo ensaio que
para aos 10 s. A retomada baixa somente o checkpoint da mesma geometria e do
mesmo workflow. O SHA-256 detecta transporte corrompido; não é autenticação.
Não carregue pickle de terceiros. O teste verifica o JSON científico e o hash
de todos os arrays do NPZ (inclusive forma e tipo), não o ZIP nem o tempo de
parede. O arquivo equivalencia.json é a evidência independente da retomada.
As compactas reutilizam o arquivo de geometria criado no instante zero. Todas
reutilizam as amostras de pressão dos microfones e o nível de reflexo. Esses
dados têm checksum. A retomada recalcula filtros, eventos e Sdom; não recebe
uma fita de disparos pronta. O modo genérico de CPU é deliberado neste teste
de igualdade, não uma recomendação de desempenho de produção.
Checkpoints expiram em um dia; métricas ficam sete.

## Rodar fora do GitHub (Linux x86-64)
Requer Python 3.12, ffmpeg e ffprobe. A execução não precisa de credencial
Claude ou GitHub. Da raiz do repositório:

    python3 -m venv .venv
    .venv/bin/pip install -r toy-experiments/v19/bancada/requirements.txt
    .venv/bin/python toy-experiments/v19/bancada/executar.py partida compacta790 /tmp/v19-bancada
    .venv/bin/python toy-experiments/v19/bancada/executar.py retomada compacta790 /tmp/v19-bancada

Para simular duas VMs, copie só transferencia para uma pasta vazia
em outro workspace com o mesmo código, versões e gravação. Se executar de
novo, use uma pasta nova. V19_DADOS e V19_RAIZ_ESTIMULOS são opções do executor:
sem elas, os diretórios e a identidade do checkpoint original continuam iguais.

## Ler as medições
Os JSONL mostram preparo, entrada de áudio, borda (filtros e ordenação),
Sdom, drenagem, intervalo quando há mais de uma apresentação, checkpoint,
retomada e exportação. A razão do bloco é segundos de execução / segundos
de áudio; não inclui o preparo inicial, drenagem, intervalo ou checkpoint.
O primeiro bloco inclui JIT se o cache Numba está frio. O arquivo .time mostra
tempo de parede da invocação, modelo de CPU e RSS máximo individual dos
processos filhos já encerrados; não é a soma de RAM de processos simultâneos.
O alvo para um bloco sustentado é ≤1.0, sem fila acumulada. Num teste real
também se medem partida, drenagem e sobras de latência separadamente.

Este teste curto demonstra infraestrutura e retomada, não tempo real e nem
desempenho no final da Chaconne com a malha madura. Para isso ainda é preciso
produzir/obter um checkpoint da carga pesada e comparar o mesmo trecho, com
a mesma saída científica. O alvo Numba generic evita usar instruções de uma
CPU que a outra VM pode não ter; não compare esse tempo diretamente com
um binário otimizado para a máquina local.
