# Inspeção no atlas único

A interface não altera o ensaio de formação V20.3. Em Ajustes, “Exibir na
cena” controla cada camada; “Ver nascimento” enquadra e volta ao instante
de criação da Uint escolhida. Para localizar a Ustr criadora, usa-se a
coordenada do registro, não uma busca de unidade próxima. A V20.2 e a V19
continuam independentes desse replay.

As paredes das Cpros têm opacidade de 24%; não escrevem profundidade
sobre a Upro ou suas incidências. O brilho branco dos fios e do microfone
usa pressão no microfone, analiticamente transformada em energia de banda.
O violeta das incidências em trânsito assinala somente incidências dos
12 pontos efetivamente processados no ensaio de formação. Dentro das Cpros
o visualizador interpola a posição sobre a trajetória registrada e usa a
velocidade de condução do ensaio (0,3 mm/ms), sem mostrar sinal além da
ponta na hora correspondente. O relógio de visualização não muda o registro.

Repetição visual da transdução: `transducao.py` reproduz o WAV exato
do piloto, mede o nível broadband e o nível por faixa, e pode recalcular
a borda integral. As 64 faixas verdes, quando o registro integral está
disponível, representam **a transdução**, não o nascimento de novas Upros.
Sem esse registro, a camada verde mostra somente as faixas amostradas.
O crescimento, a constituição e o contato ainda leem o registro inicial
de seis pontos por orelha; nenhuma ligação é adicionada pela interface.

Para reproduzir os pulsos na Cpro, usar os mesmos parâmetros e caminhos
descritos no README, substituindo a geração de entrada por
`entrada_leve.py`. Ela reusa os pontos historicamente verificados, calcula
a atenuação em blocos depois do reflexo contínuo e não repete a verificação
integral dos primeiros 250 ms. Em seguida:

```sh
python "$D/pulsos.py" sala.json v203-pulsos-cpro.bin.gz
```

O cabeçalho binário lista as origens `lado:faixa:ponto`. Cada evento
contém tempo em milissegundos (Float64) e magnitude da V18 (Float32).
O WAV reproduzido no arquivo público é o mesmo do piloto já publicado.
