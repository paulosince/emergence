# EMERGENCE — V19
## Orientação complementar à correção 06: proliferação local de Ustr

**Destinatária:** Claudinha  
**Data:** 1º de dezembro de 2026  
**Referência:** `proposta-correcao-06-glia.md`, commit `4c3406f` (conforme informado na conversa).  
**Natureza:** diretriz científica complementar; não constitui aprovação integral da proposta nem autorização para executar experimentos.

### 1. Diretriz

Não introduzir um mecanismo específico de redução da proliferação das Ustr ao longo do desenvolvimento. A redução, caso ocorra, deverá resultar das próprias dinâmicas representacionais e organizacionais do sistema.

A observação que motiva esta orientação é que, nos experimentos anteriores do EMERGENCE, a criação de Uints diminuiu à medida que as malhas existentes passaram a ser reutilizadas. A correção 06 deve preservar essa propriedade, sem induzi-la artificialmente.

A hipótese de trabalho é que, se a reutilização reduzir a criação de novas Uints e, consequentemente, a demanda organizacional que exige novas Ustr, a proliferação glial também poderá diminuir espontaneamente. Não é necessário introduzir uma regra adicional para produzir esse comportamento antes de verificar se as regras propostas já são suficientes.

### 2. Implicações para o mecanismo

- Não introduzir curva temporal de maturação, redução programada da taxa de divisão ou inibição adicional destinada a reproduzir a diminuição da proliferação observada na literatura.
- Preservar as regras vigentes de formação e reutilização de Uints. A criação dinâmica de Ustr não deve alterar essas regras para favorecer artificialmente a hipótese.
- Manter a proliferação condicionada à demanda organizacional local, conforme o mecanismo que vier a ser aprovado para a correção 06.
- Distinguir os parâmetros operacionais necessários ao mecanismo de divisão (por exemplo, limiar, decaimento e intervalo entre divisões, ainda sujeitos à aprovação) de um mecanismo adicional destinado a reduzir a proliferação ao longo do desenvolvimento.
- Caso exista um teto computacional de Ustr, tratá-lo exclusivamente como proteção operacional. Sua atuação deve ser registrada e não poderá ser interpretada como estabilização espontânea.

### 3. Hipótese e ressalva

**Hipótese:** a dinâmica representacional já existente, associada a um mecanismo local de criação de Ustr que a preserve, pode ser suficiente para produzir a redução espontânea da proliferação glial.

A hipótese não pressupõe equivalência entre criação de Uints e demanda glial. Na proposta A, a divisão é desencadeada por demanda não atendida associada a comparações que não puderam ser realizadas. Essa demanda poderá persistir mesmo quando a criação de Uints diminuir, inclusive durante a reutilização de malhas.

Portanto, a diminuição da criação de Uints não garante, por si só, a diminuição da proliferação de Ustr. Essa relação deverá ser investigada, sem redefinir a demanda ou ajustar o mecanismo exclusivamente para obter o resultado esperado.

### 4. Instrumentação e análise

Acrescentar ao plano de instrumentação, quando ainda não contemplados, os seguintes registros por janela temporal previamente definida:

| Variável | Finalidade |
|---|---|
| Número e taxa de criação de Uints | Verificar a preservação da dinâmica representacional. |
| Reutilização de malhas | Acompanhar a propriedade já observada em experimentos anteriores, preservando sua definição operacional vigente. |
| Demanda organizacional não atendida | Investigar se acompanha a criação de Uints ou se persiste durante a reutilização. |
| Número e taxa de criação de Ustr | Verificar a trajetória da proliferação glial. |
| População de Ustr e Uints | Contextualizar taxas absolutas e, quando pertinente, normalizadas por população. |
| Acionamento de limites computacionais | Distinguir estabilização espontânea de interrupção imposta. |

Sempre que a instrumentação permitir, distinguir demanda decorrente de expansão espacial, saturação de capacidade e comparações não realizadas em territórios existentes. Não introduzir uma classificação que altere o comportamento do motor apenas para viabilizar a medição.

Integrar esta investigação ao pré-registro já proposto para as três disposições espaciais da V19 (Planar, Planar encurtada e Volumétrica encurtada), preservando as comparações estática × dinâmica. Não criar novos braços experimentais sem justificativa e aprovação. Os nomes das hipóteses já existentes (G1–G4) não devem ser alterados sem conferir o documento original.

### 5. Interpretação dos resultados

- **Compatibilidade com a hipótese:** a reutilização aumenta, a criação de Uints diminui, a demanda não atendida diminui e a criação de Ustr também diminui, sem imposição de limites que expliquem a queda. O resultado sustenta a hipótese nas condições ensaiadas, mas não demonstra sozinho causalidade ou suficiência geral.
- **Redução de Uints sem redução de Ustr:** investigar a origem da demanda residual, a reorganização territorial e possíveis realimentações introduzidas pela divisão. Não corrigir automaticamente o resultado para fazê-lo convergir com a hipótese.
- **Perda da dinâmica de reutilização ou alteração relevante da criação de Uints:** investigar se a correção 06 interferiu na organização representacional antes de interpretar a trajetória glial como consequência das dinâmicas anteriores.
- **Estabilização por teto, interrupção da entrada ou perda de atendimento:** não classificar automaticamente como autorregulação emergente. Considerar a exposição a estímulos e as condições de atendimento na interpretação.

Os critérios quantitativos, as janelas de análise e as condições de comparação deverão ser especificados antes das execuções, evitando escolhas retrospectivas orientadas pelo resultado.

### 6. Relação com a literatura

Ge et al. (2012), *Local generation of glia is a major astrocyte source in postnatal cortex*, Nature 484, 376–380. DOI: [10.1038/nature10959](https://doi.org/10.1038/nature10959).

A redução da proliferação astrocitária durante o desenvolvimento, relatada nesse trabalho, constitui uma referência biológica, não uma curva a ser reproduzida por imposição. O encadeamento proposto para o EMERGENCE é uma hipótese própria do projeto; não se atribui aos autores a demonstração desse mecanismo.

### 7. Encaminhamento

Revisar a proposta da correção 06 e sua minuta de pré-registro à luz desta orientação. Indicar eventuais incompatibilidades com o mecanismo proposto, especialmente quanto à origem da demanda não atendida e às consequências da divisão territorial para a reutilização das malhas.

As demais decisões da seção 7 da proposta original permanecem em aberto. Esta orientação não aprova automaticamente a alternativa A, parâmetros numéricos, regras de repartição territorial, ablações ou nomenclatura.

**Princípio metodológico:** não programar o fenômeno cuja emergência se pretende investigar. Se o mecanismo existente for suficiente, não acrescentar outro; se não for, investigar a insuficiência antes de propor uma intervenção.
