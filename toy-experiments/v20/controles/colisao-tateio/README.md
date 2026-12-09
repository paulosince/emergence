# Exploração tátil 3D · bancada local

Controle geométrico com corpo da Uint, camada passiva de 2 µm (0,020 a 0,022 mm)
e Upros tratadas como volumes ao redor dos segmentos. Não há áudio, ITS, marcas,
aceite, repulsa nem conexão. A cena desenha os segmentos aceitos; propostas
rejeitadas são eventos no registro, não projeções reais. A aparência da Uint
é ilustrativa; o raio externo da camada vem dos dados.

Cada ponta testa um passo curto ao redor de sua direção local. Se o passo
penetraria um volume, testa um avanço menor ou novos ângulos sorteados em
três dimensões. Não recebe um mapa do obstáculo, uma direção de fuga pronta
ou a posição do destino. Se todas as propostas falham, a unidade pode esperar.
A ordem de processamento é fixa nesta bancada; não é uma solução distribuída
de simultaneidade.

Reproduzir: `python rodar.py --seed 701`. O arquivo gerado deve coincidir com
`bancada-v20/colisao-tateio.json`. Testes: aproximação da camada, cruzamento
perpendicular e encontro de frente. O ensaio compara trajetórias sintéticas,
não direcionamento biológico ou constituição de uma conexão.
