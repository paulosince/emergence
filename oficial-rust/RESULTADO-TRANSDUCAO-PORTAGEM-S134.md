# S132–S134 — Auditoria da cóclea e dependência numérica do lote

**Escopo:** pré-V21, candidato no ramo `auditoria/v21-t25-influencia`. Nenhum resultado oficial nem reconhecimento. Referência Python V18 original; sinais elementares de 500/3500 Hz, dois ouvidos, 7.680 amostras por ouvido, três trechos. Magnitudes pós-porta são da simulação virtual da V18, não Upros físicas.

| Comparação | Comandos com bits diferentes | Emissões comparadas | Origem/quantidade/passagem/magnitude pós | Instantes V18 binários diferentes | Instantes em grade (teto 1 fs) diferentes | Máximo diferença em grade |
|---|---:|---:|---|---:|---:|---:|
| Rust FIR direta vs V18 bloco (S132 run 52762757794) | 961.721/983.040 | 349.424 | 0 | 27.098 | 80 | 1 fs |
| Rust FIR direta vs V18 bloco (S134 run 52763227015, debug) | 961.721/983.040 | 349.424 | 0 | 27.069 | 84 | 1 fs |
| V18 bloco vs V18 contínua (S134) | 949.253/983.040 | 349.424 | 0 | 26.574 | 94 | 1 fs |
| Rust FIR direta vs V18 contínua (S134, release) | 959.721/983.040 | 349.424 | 0 | 22.055 | 86 | 1 fs |

O reflexo bilateral e sua atenuação foram bitwise idênticos à referência corrigida. O desvio máximo de comando na FIR direta foi 1,943e−15 Pa; o próprio Python em bloco vs contínuo resultou em 1,610e−15 Pa no ouvido esquerdo e 1,388e−15 Pa no direito.

A referência original calcula a convolução por FFT/overlap-add; sua classe contínua aplica a mesma operação à composição de histórico e bloco. Os dois caminhos matemáticos não são numericamente idênticos. O problema não é ausência de eventos nem magnitude: é a localização temporal em um universo de quanta. A contagem também variou entre runs do mesmo teste S132 (80/84). Não se atribui causa específica dessa variação sem isolar ambiente e comparar as mesmas entradas binárias; exportação/coefs são novamente gerados em cada execução. A análise de partição usa o mesmo hardware, estímulo e ambiente na mesma execução.

**Conclusão negativa:** não se demonstrou equivalência discreta fim a fim com V18. Não escolher tolerância, arredondamento ou atraso para fazer o teste passar. A decisão de equivalência operacional depende do contrato temporal/numerical entre hardware e universo, que deve ser explicitamente escolhido, não inferido de agregados. A V18 já contém comportamento dependente da partição, portanto não há uma única sequência de bits histórica para o mesmo estímulo sem fixar seu procedimento. Uma implementação determinística candidata precisa ser acompanhada de auditoria de estabilidade da decisão e causalidade, inclusive próximo de fronteiras de quantização e de limiar. Diferença de 1 fs não pode ser descartada por ser pequena.

**Evidências:** [S132 corrigido](https://github.com/paulosince/emergence/actions/runs/52762757794); [S134](https://github.com/paulosince/emergence/actions/runs/52763227015); [S131 motor condicionado aos mesmos comandos](RESULTADO-TRANSDUCAO-PORTAGEM-S131.md). O S134 da referência usa o motor Rust já validado bitwise no S131 para calcular ambos os conjuntos de comandos originais; o comparador não muda as entradas. S132 e S134 retornam falha corretamente para equivalência discreta.

**Repetição controlada por perfil:** [run 52763596434](https://github.com/paulosince/emergence/actions/runs/52763596434), revisão `3853556c69257d34582c10d9edf32fc11dc29302`. Mesmo artefato de referência nos dois perfis Rust; 84 diferenças discretas e 27.069 diferenças binárias em ambos, traços candidatos debug/release byte a byte (`cmp=0`). A referência bloco versus contínua repetiu as 94 diferenças; Rust versus contínua repetiu 86. A falha de equivalência em ambos os perfis foi intencionalmente preservada. [S135](https://github.com/paulosince/emergence/actions/runs/52763401599) validou a integração de driver Utrd bruto (349.424 eventos) sem aplicar repasse Upro virtual.
