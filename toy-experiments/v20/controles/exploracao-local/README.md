# V20 · Bancada local de crescimento em passos

Usa duas Upros, uma Uint preexistente e entradas sintéticas, sem atlas, som, ou alvo cadastrado. Não é a campanha V20.

A detecção local é avaliada a cada 0,1 ms; a Upro avança 5,4 µm a cada 0,6 ms enquanto livre, a partir do nascimento, inclusive depois das entradas. As incidências servem para liberar glutamato quando alcançam a ponta. Elas não determinam o avanço. O intervalo de 64 ms limita a observação, não é uma regra de freio da arquitetura. Velocidade e tempos são instrumentais, não medidas biológicas.

A próxima direção combina orientação inicial com a diferença do campo em seis direções cardeais. O campo compacto decai exponencialmente; a ponta não consulta identidade ou posição do alvo. O ensaio não separa o efeito de sinal próprio do de vizinhos. A Uint pode liberar ITS de um receptor que detecta glutamato e prolongar sua espinha naquela direção. O aceite exige contato físico e as marcas locais na ordem Uint → Upro. Não há poda, integração funcional ou condução após aceite neste ensaio.

Com direção variável, houve 60 liberações de glutamato, 6 de ITS, seis prolongações (até 35 µm), desvios máximos de 37,5° e 54,2° e três observações de contato sem aceite. O controle sem mudança de direção não registrou contato. Uma bancada não estabelece que a orientação melhore a conexão; parâmetros e configurações ainda precisam de controles.

A interface desacelera 500× e usa os pontos executados, sem interpolar caminhos. Roxo indica unidade representacional; verde e âmbar indicam respectivamente os campos de glutamato e ITS. A projeção realça brilho e espessura para inspeção, sem mudar raio de alcance, instantes, trajetos ou regras físicas. O replay musical anterior continua separado e não contém prolongações.

Reprodução: no diretório deste controle, com NumPy instalado, rodar `OPENBLAS_NUM_THREADS=1 python -m unittest -v` e `OPENBLAS_NUM_THREADS=1 python rodar.py`. A variante principal do JSON de replay corresponde a `bancada-v20/exploracao-local.json`. Os JSON completos acrescentam `audit` e `paths[].steps`.
