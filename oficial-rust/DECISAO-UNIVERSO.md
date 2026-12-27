# Decisão · universo oficial em Rust

**Decisão de Paulo em 27/12/2026.**

- Um único universo tridimensional compartilhado por tudo que ocorrer na implementação oficial em Rust.
- Espaço discreto: voxel cúbico de **1 picômetro de lado**. O voxel é a menor unidade espacial do modelo; não existem frações de voxel no universo.
- Tempo discreto: **1 femtossegundo por instante**. Não existem instantes intermediários no modelo.
- Representação inteira: a primeira implementação usa coordenadas `i64` e instante `u128`; limites e endereçamento global das coordenadas permanecem em discussão. Verificar operações e comunicar capacidade esgotada.
- Réguas e relógios comuns convertem escalas de trabalho para as unidades fundamentais. As primitivas atuais expõem o resto; apresentação pode arredondar automaticamente sem alterar o estado. Política de arredondamento que afete configuração ou dinâmica deve ser definida e rastreável conforme o experimento. [Arquitetura e padrões](ARQUITETURA-E-PADROES.md).
- Consultas e descrições compactas podem usar escalas maiores, desde que preservem as decisões do universo discreto. O índice de busca não é a ocupação e não pode descartar interação possível.
- Estrutura separada das implementações e interfaces históricas. A interface oficial nova será uma camada de observação separada do backend.

Essas unidades definem a realidade inicial do modelo, não demonstram suficiência física nem equivalência com V18–V20. São versionáveis se o responsável decidir alterá-las. A escolha do tipo é de engenharia; o conjunto `i64³` é finito, não uma afirmação sobre fronteira física.

## Ainda em aberto

Regras de ocupação de voxels, geometria e propriedades das Upros, crescimento, contato, critérios de ligação e temporização dos efeitos. Não presumir que predicados contínuos são equivalentes à geometria discreta. O salto entre eventos deverá respeitar a causalidade e a ordem do modelo quando a agenda for especificada; ainda não há agenda implementada. Métodos e limites de eficiência devem ser medidos em cargas representativas.

Referências: [organização anterior](../organizacao/rust/core/README.md) · [T23](../auditoria/T23-RESOLUCAO-TEMPOROTOPOLOGICA.md).
