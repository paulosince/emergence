# V0.19 · Campanha de especificidade: resultado sem leitura

**04/12/2026.** A campanha segue o [protocolo de diagnóstico da especificidade](protocolo-diagnostico-especificidade.md) e o [adendo da malha percorrida](adendo-especificidade-malha-percorrida.md). Os números estão **sem leitura**.

## Execução

- **Braços:** 12, nas duas volumétricas.
  - **R7:** rodada 7.
  - **A:** R7 + estabilidade, poda de ramos, poda de Uints e poda de glias. É o "tudo" da rodada final.
  - **B:** A + sem a deriva do dia.
  - **C:** A + pf = 1.
  - **D:** A + sem a deriva do dia + pf = 1.
  - **E:** A + sem o dia no relógio.
- **Onde rodou:** na nuvem, em pedaços retomados. O estado é salvo a cada 15 min, e há uma retomada forçada logo depois do intervalo 3 (`V19_PAUSA=3,0`).
- **Defeito de retomada:** achado e corrigido durante a campanha. O registro está em [defeito-retomada-podas.md](defeito-retomada-podas.md). Os braços A foram refeitos com a correção.
- **Conferências de identidade:** todas bateram.
  - R7 é idêntico à rodada 7 arquivada, fora os 2 contadores novos.
  - As medidas pré-registradas de R7 são idênticas às arquivadas da rodada 7.
  - A, retomado à força depois do intervalo 3, é idêntico à execução contínua.
  - B e E são iguais a A até o 1º intervalo; D é igual a C até o 1º intervalo.
  - Na apresentação 1, C e D são iguais a R7, porque pf = 1 é a única diferença antes do 1º intervalo.
- **Memória:** o limite do ambiente é de 6 GiB. Houve três processos mortos por falta de memória, todos retomados do estado salvo, sem perda de resultado. O estado salvo passou a ser gravado sem cópias.
- **Dados:**
  - `motor/dados/esp-{r7,a,b,c,d,e}-{compacta263,compacta790}-esq.json`;
  - `motor/dados/esp-*-medidas.json`;
  - `analise/dados/esp-medidas-gerais.json`, gerado por `analise/campanha_medidas.py`.
- **Pendente:** as quatro partes da malha percorrida (percurso, tempo relativo, contribuição e integração). Esperam o congelamento dos nulos de percurso e de tempo, na revisão da Clara. O registro de participações (1 Uint em 16) e as chegadas por ramo estão salvos nos `.npz`.

## Controle da especificidade (ext.controle, o mesmo da rodada 7)

| Braço | Volumétrica | Disparos: Gym×Gym | Gym×Chaconne | Contraste | Nulo por postos: contraste | Entrada aferente: contraste | Excede o nulo |
|---|---|---|---|---|---|---|---|
| R7 | encurtada (263) | 0.908 | 0.640 | 0.268 | 0.213 | 0.192 | sim |
| A | encurtada (263) | 0.570 | 0.476 | 0.094 | 0.323 | 0.189 | não |
| B | encurtada (263) | 0.909 | 0.586 | 0.323 | 0.230 | 0.192 | sim |
| C | encurtada (263) | 0.549 | 0.438 | 0.111 | 0.313 | 0.188 | não |
| D | encurtada (263) | 0.911 | 0.657 | 0.254 | 0.207 | 0.191 | sim |
| E | encurtada (263) | 0.906 | 0.574 | 0.332 | 0.234 | 0.192 | sim |
| R7 | não encurtada (790) | 0.868 | 0.631 | 0.237 | 0.226 | 0.184 | sim |
| A | não encurtada (790) | 0.481 | 0.443 | 0.039 | 0.317 | 0.182 | não |
| B | não encurtada (790) | 0.871 | 0.588 | 0.283 | 0.233 | 0.184 | sim |
| C | não encurtada (790) | 0.475 | 0.432 | 0.043 | 0.313 | 0.182 | não |
| D | não encurtada (790) | 0.872 | 0.645 | 0.227 | 0.220 | 0.184 | sim |
| E | não encurtada (790) | 0.867 | 0.577 | 0.290 | 0.238 | 0.184 | sim |

## Diferenças aritméticas do contraste dos disparos (sem leitura)

| Diferença | Encurtada | Não encurtada |
|---|---|---|
| B − A | +0.230 | +0.244 |
| D − C | +0.142 | +0.184 |
| C − A | +0.018 | +0.004 |
| D − B | -0.069 | -0.056 |
| (D − C) − (B − A) | -0.087 | -0.060 |
| E − A | +0.239 | +0.251 |
| E − B | +0.009 | +0.007 |
| E − R7 | +0.064 | +0.053 |
| A − R7 | -0.175 | -0.198 |

## Populações ao fim de cada apresentação (Uints criadas · ramos)

| Braço | Volumétrica | ap1 | ap2 | ap3 | ap4 | ap5 |
|---|---|---|---|---|---|---|
| R7 | encurtada (263) | 33.959 · 183.811 | 45.581 · 261.213 | 49.052 · 300.094 | 52.267 · 336.104 | 56.658 · 367.465 |
| A | encurtada (263) | 33.927 · 183.731 | 44.357 · 245.896 | 46.848 · 264.801 | 48.853 · 281.317 | 52.873 · 307.049 |
| B | encurtada (263) | 33.927 · 183.731 | 45.510 · 261.713 | 49.096 · 301.308 | 52.482 · 340.292 | 56.937 · 372.880 |
| C | encurtada (263) | 33.959 · 183.811 | 44.342 · 245.622 | 46.653 · 262.733 | 48.445 · 277.130 | 52.339 · 301.305 |
| D | encurtada (263) | 33.959 · 183.811 | 45.610 · 261.417 | 49.105 · 300.545 | 52.410 · 338.077 | 56.798 · 371.052 |
| E | encurtada (263) | 33.927 · 183.731 | 45.500 · 261.279 | 49.042 · 300.740 | 52.431 · 338.978 | 56.870 · 371.205 |
| R7 | não encurtada (790) | 17.436 · 104.176 | 33.346 · 190.589 | 38.548 · 231.482 | 42.356 · 265.193 | 47.705 · 303.808 |
| A | não encurtada (790) | 17.435 · 104.132 | 32.933 · 184.572 | 37.199 · 209.604 | 40.035 · 228.818 | 44.922 · 261.843 |
| B | não encurtada (790) | 17.435 · 104.132 | 33.303 · 190.944 | 38.573 · 232.606 | 42.578 · 268.792 | 47.950 · 307.874 |
| C | não encurtada (790) | 17.436 · 104.176 | 32.966 · 184.690 | 37.083 · 208.045 | 39.833 · 226.254 | 44.627 · 258.221 |
| D | não encurtada (790) | 17.436 · 104.176 | 33.349 · 190.804 | 38.562 · 232.000 | 42.500 · 267.067 | 47.852 · 306.595 |
| E | não encurtada (790) | 17.435 · 104.132 | 33.290 · 190.650 | 38.523 · 232.115 | 42.488 · 267.369 | 47.830 · 305.888 |

## Medidas pré-registradas da rodada 7 (medida_principal.py, aprender 1,2; volta 3,4; diferente 5)

| Braço | Volumétrica | Previsão 1 (Kolodin / Coleman) | 2(a) Chaconne | 2(b) comuns · exclusivos (razão) | 2(c) virgens: Chaconne · volta | Baiocchi |
|---|---|---|---|---|---|---|
| R7 | encurtada (263) | 0.990 / 0.987 | 0.929 | 0.992 · 0.949 (1.044) | 0.369 · 0.031 | 0.981 |
| A | encurtada (263) | 0.995 / 0.978 | 0.926 | 0.916 · 0.903 (1.014) | 0.415 · 0.041 | 0.984 |
| B | encurtada (263) | 0.990 / 0.972 | 0.929 | 0.961 · 0.907 (1.059) | 0.362 · 0.029 | 0.981 |
| C | encurtada (263) | 0.995 / 0.979 | 0.926 | 0.911 · 0.900 (1.013) | 0.430 · 0.045 | 0.984 |
| D | encurtada (263) | 0.990 / 0.973 | 0.928 | 0.957 · 0.907 (1.055) | 0.370 · 0.030 | 0.981 |
| E | encurtada (263) | 0.990 / 0.973 | 0.928 | 0.960 · 0.910 (1.055) | 0.364 · 0.029 | 0.981 |
| R7 | não encurtada (790) | 0.991 / 0.983 | 0.864 | 0.992 · 0.997 (0.994) | 0.486 · 0.060 | 0.940 |
| A | não encurtada (790) | 0.994 / 0.974 | 0.860 | 0.931 · 0.977 (0.953) | 0.538 · 0.067 | 0.940 |
| B | não encurtada (790) | 0.990 / 0.969 | 0.864 | 0.971 · 0.982 (0.989) | 0.482 · 0.058 | 0.940 |
| C | não encurtada (790) | 0.995 / 0.975 | 0.860 | 0.929 · 0.974 (0.954) | 0.550 · 0.069 | 0.940 |
| D | não encurtada (790) | 0.990 / 0.969 | 0.863 | 0.969 · 0.977 (0.991) | 0.484 · 0.059 | 0.940 |
| E | não encurtada (790) | 0.990 / 0.969 | 0.864 | 0.970 · 0.986 (0.984) | 0.486 · 0.058 | 0.940 |

## Podas por intervalo (Uints podadas · ramos podados)

| Braço | Volumétrica | int. 1 | int. 2 | int. 3 | int. 4 |
|---|---|---|---|---|---|
| A | encurtada (263) | 0 · 0 | 0 · 0 | 125 · 2253 | 56 · 6028 |
| B | encurtada (263) | 0 · 0 | 0 · 0 | 128 · 1800 | 47 · 4435 |
| C | encurtada (263) | 0 · 0 | 0 · 0 | 128 · 2225 | 59 · 6324 |
| D | encurtada (263) | 0 · 0 | 0 · 0 | 125 · 1777 | 47 · 4578 |
| E | encurtada (263) | 0 · 0 | 0 · 0 | 129 · 1810 | 45 · 4507 |
| A | não encurtada (790) | 0 · 0 | 0 · 0 | 113 · 1344 | 44 · 3770 |
| B | não encurtada (790) | 0 · 0 | 0 · 0 | 114 · 1315 | 32 · 2179 |
| C | não encurtada (790) | 0 · 0 | 0 · 0 | 114 · 1347 | 44 · 3939 |
| D | não encurtada (790) | 0 · 0 | 0 · 0 | 112 · 1312 | 26 · 2283 |
| E | não encurtada (790) | 0 · 0 | 0 · 0 | 114 · 1313 | 31 · 2240 |
