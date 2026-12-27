# Core oficial · módulos

- `espaco`, `tempo` e `medidas`: universo comum, coordenadas, instantes e conversões.
- `universo`: relógio independente do robô; não é agenda nem verifica prazos.
- [`adam/`](src/adam/README.md): área do primeiro robô; geometria estática do corpo e processos endógenos fora do Sdom, e `sdom/` para o domínio representacional.
- `adam/sdom/integracao`: Uint instrumental adaptada a fs; comparação pareada cobre um traço, não equivalência completa.
- `adam/sdom/parametros`: grandezas físicas convertidas para pm/fs, ainda não mecanismos operacionais.
- `adam/sdom/ensaio`: bancada instrumental que associa Uints localizadas ao relógio do universo e impede ultrapassar seus prazos locais conhecidos.

O cadastro de Uint e entrega de incidências são manuais no ensaio. A casca estática de Adam possui partes, coordenadas neutras e metadados de articulações; não há movimento, colisão, constituição autônoma, ocupação, agenda geral, física do corpo ou sentidos. A estrutura de arquivos não prova implementação ou validação. Utrd/Pcrt e as fronteiras de transdução permanecem por definir.

Testes na nuvem: [core-oficial-rust](../../../.github/workflows/core-oficial-rust.yml).
