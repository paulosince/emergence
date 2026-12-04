# V19: nomes oficiais das rodadas

Usar exatamente os nomes definidos por Paulo da Silva em 4 de dezembro de 2026.
São os nomes para relatórios, protocolos, figuras, interface e comunicação.

| Nome oficial | Disposição | Percurso do nervo | Identificador legado |
| --- | --- | --- | --- |
| **Planar** | Planar | 790 cubos | `faixa790` |
| **Planar encurtada** | Planar | 263 cubos | `faixa263` |
| **Volumétrica** | Volumétrica | 790 cubos | `compacta790` |
| **Volumétrica encurtada** | Volumétrica | 263 cubos | `compacta263` |

## Como falar das execuções

- **Rodada**: execução de uma configuração a partir do instante zero. Ao trocar de uma dessas quatro configurações para outra, reiniciar todo o Sdom. Não transferir malha, pesos, reservas, fila ou estado de uma configuração para outra.
- **Apresentação**: execução de uma gravação ou obra dentro de uma rodada. O estado do mesmo cérebro passa de uma apresentação para a seguinte, conforme o protocolo.
- **Retomada**: continuação da mesma rodada a partir de seu próprio checkpoint. Trocar de VM não cria outra rodada.
- **Condição experimental**: regra ou controle aplicado a uma rodada. Quando mencionar A–E ou a referência R7 na campanha de especificidade, usar o código da condição e o nome oficial da configuração, por exemplo, “condição D na Volumétrica”.

Não chamar as configurações espaciais de “braços”. Os nomes à direita servem só para ler argumentos, arquivos e registros já existentes; não são nomes científicos ou de interface. Em particular, `compacta790` é **Volumétrica**, sem adjetivo. “Encurtada” distingue o percurso de 263 cubos, não uma redução do volume da disposição.

Esta convenção não altera o motor, os parâmetros, o histórico ou os artefatos existentes.
