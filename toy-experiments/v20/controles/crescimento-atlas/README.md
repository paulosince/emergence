# Controle de crescimento no SDOM · Rondó alla turca

Ensaio instrumental, não a campanha V20. Reutiliza `PontaLivre` do controle anterior, com o mesmo pulso em sino e os mesmos valores provisórios de condução, amplitude, passo e campo. O painel aprovado permanece o padrão; o parâmetro `crescimento=1` abre esse registro na mesma cena.

- **Entrada:** 907 incidências nativas da V18 em seis pontos por Utrd; os canais são sincronizados neste controle. O áudio aprovado tem SHA-256 `a786560958c751e29849d8744255fba0fd2447cd1d5aa08a855a6c85f4897ac1`. Entraram apenas os 800 ms entre 0,222 e 1,022 s da gravação. O final do replay é silêncio; o relógio da execução continua até 879,1 ms.
- **Geometria:** mesma cóclea, atlas e população inicial de 213.000 Ustrs da interface. A origem de cada Upro é o ponto real da faixa e da intensidade no arquivo de coordenadas. Os guias já existentes das Cpros são **entrada geométrica do corredor** neste controle, não uma curva adicionada depois nem evidência de orientação emergente.
- **Crescimento:** o registro tem 12 nascimentos e 98.762 deslocamentos efetivos. Cada avanço usa o comprimento efetivamente percorrido; o replay não interpola eventos nem estende linhas até um alvo. O arquivo compactado retém todos os instantes e os pontos na precisão Float32 usada pela cena.
- **Campo:** cada depósito, com posição, instante e magnitude, é registrado quando uma incidência alcança a ponta livre. No controle, o campo cai com a distância dentro de **40 µm** e decai até sair do registro local aos **2 ms**. O campo do ensaio não tem uma frente de expansão: o halo verde projeta o perfil espacial e temporal do núcleo já usado na bancada. Grão gráfico não é partícula. A posição das origens, o atraso entre incidência e chegada e a amplitude dos depósitos não são inferidos no navegador.
- **Limite:** 1.814 liberações; Upros avançaram 2,08–2,12 mm. Nenhuma Uint nasceu. A menor distância entre depósito e centro de Ustr foi 33,76 mm, além dos 0,10 mm que limitam a detecção no controle (raio do campo mais distância do sensor ao corpo). Não foi preciso simular o receptor nesse caso. Não foram ensaiados aceite, convergência, Tiamat ou reuso. Não há propagação do som no ar registrada nesta condição; o áudio é o estímulo real, não um mapa acústico.

Para reproduzir a partir da raiz do repositório, com Python/NumPy/SciPy e Node:

```sh
p=toy-experiments/v20/controles/crescimento-atlas
python "$p/rodar.py" bancada-v20 /caminho/Mozart-Rondo-alla-turca-com-rubato.mp3 /tmp/formacao-mozart.json
python "$p/compactar.py" /tmp/formacao-mozart.json /tmp/formacao-mozart.json.gz
```
