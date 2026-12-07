# Controle de crescimento coclear · Rondó alla turca

Não é a V20 oficial. Isola a constituição e o crescimento antes do teste separado de aceite. Sem poda, sem meta e sem ligação binaural instalada. Não testa Tiamat, integração, disparo, reuso, nem a seleção de padrões de 1 ms.

## Reproduzir

A partir de `toy-experiments/v20`, com NumPy e SciPy:

```sh
python simulacao/controle_coclear_v20.py controles/formacao-mozart/entrada.json controles/formacao-mozart/ancoras.json /tmp/mozart-sync.json
python simulacao/controle_coclear_v20.py controles/formacao-mozart/entrada.json controles/formacao-mozart/ancoras.json /tmp/mozart-atraso.json --atraso 0.45
python -m unittest discover -s testes -p teste_percorrimento_local.py
```

São 907 incidências nativas de seis pontos transdutivos por ouvido, entre 222 e 1.022 ms do Rondó com rubato. Resolução interna de observação de 0,1 ms, preservando os instantes de entrada. A comparação desloca o canal direito em 0,45 ms: é um controle instrumental submilissegundo, não a condição de sala. As duas condições conservam as mesmas sementes, 2020 e 2021, e a mesma população de 106.500 por lado. As duas Utrds compartilham o relógio e o espaço.

`ancoras.json` carrega os centros de seis faixas da geometria da V19, não a localização exata de cada ponto transdutivo; o número do ponto é preservado. O corredor de teste é comum até a região de entrada, mas não determina uma Uint alvo. Diferentemente de um traço só no visualizador, cada deslocamento no corredor está no log e entra no comprimento percorrido. As caixas de núcleo preservam o volume de referência (~15,49 mm³ cada), mas a forma e o posicionamento são aproximados. O sorteio é graduado em 11 faixas, 2:1 da entrada ao fundo. Esses números, a condução, o ganho, o campo e a duração da expansão são escolhas explícitas de controle. Não são parâmetros biológicos inferidos nem ajustes feitos depois de ver quantas ligações surgiram.

## O que mudou

- Cada Upro começa quando chega a primeira incidência de sua posição de entrada. A incidência só deposita sinal quando alcança o comprimento já construído. Pulsos de avanço em sino se somam e têm uma cauda; no silêncio, sem pulso prévio, não há crescimento.
- A expansão de uma Ustr começa localmente e é registrada desde a ponta. A nova unidade só pode atuar como sensor quando a expansão termina. Há um teste isolado para isso. **Neste controle musical a expansão não chegou a ser acionada**, pois não houve detecção na região.
- Cada deslocamento guarda o instante e as posições antes/depois. O log guarda a entrada original e a chegada à ponta. Os IDs são de auditoria; não selecionam destinos.
- O resultado inclui só formação e percorrimento até a ponta. A integração com a PCRT funcional (aceite, aferência à Uint, integração e reuso) continua pendente. Não publicar este controle como demonstração consolidada.

## Resultado

Nos dois braços nasceram 12 Upros, com 1.814 chegadas nas pontas livres. As pontas avançaram 2,08–2,12 mm. Todas pararam entre 0,52 e 0,54 mm antes da entrada do núcleo, com **zero Uints e zero Ustrs novas**. Os logs têm 98.762 e 98.761 deslocamentos; o número de quadros é instrumental e não mede diferenças de formação.

Isso corrige o salto inicial da bancada e mostra onde o processo parou com esses parâmetros. Não permite concluir sobre convergência binaural, nem autoriza aumentar o ganho para forçar uma ligação. O próximo controle precisa testar a passagem ao núcleo sob comprimento e escala de crescimento pré-declarados.
