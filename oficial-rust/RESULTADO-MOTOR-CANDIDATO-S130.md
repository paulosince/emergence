# S130 — Agenda única candidata e próximos passos da V21

**Princípio do responsável, 30/12/2026:** “O que estamos ‘engenheirizando’ são as regras. A física e o cubo mágico. O resto é unir as peças”. Não instalar resultados de representação, seleção por classe ou relações que o programa deve constituir.

## Marco concluído

[Run 52754961917](https://github.com/paulosince/emergence/actions/runs/52754961917), revisão e617fab1a90fc32f2692b3d31394b15f4a67bc67. [Motor candidato](https://github.com/paulosince/emergence/blob/auditoria/v21-t25-influencia/oficial-rust/backend/core/src/adam/sdom/motor_candidato.rs).

O processador de Ustrs e o estado local das Uints agora podem operar sob a mesma Agenda/Universo, sem relógios particulares. Preparação de lotes antes de publicação, prazos da Uint no relógio global, agrupamento por instante e identidade, traços de registros canônicos. Eventos Ustr e Uint instrumentais coincidentes no mesmo instante foram processados sem ordenar causalmente as incidências simultâneas. Comparação exata com os processadores isolados:

- **34 eventos Ustr preservados integralmente**;
- **4 lotes Uint preservados integralmente**, com disparo/refratariedade/consumo coincidentes;
- **105 testes debug e 105 release**, todos aprovados. Traços de transporte, limiar, geometria Upro, atraso Upro e crescimento comparados byte a byte.

As entradas Uint nesta bancada são explicitamente instrumentais: ainda não há entrega por Upro efetivamente constituída. Não confundir agenda candidata com motor oficial, nem prova de integração com prova de representação. A interface de dispersão continua pendente de partículas/difusão reais.

## Próximos passos — integração, não multiplicação de bancadas

1. **Fechar o percurso material Upro na agenda.** Integrar transdução Rust, identidades de origem/ramo, geometria, condução e crescimento (prazo basal/teto NB, guiamento, desvio, exploração e contato). O caminho tem que ser resultado do mecanismo, não fornecido pelo observador.
2. **Ligar Ustr ao processo constitutivo.** Usar terminais expostos, dispersão física com calibração fundamentada no NB e campos de influência apenas para conexão de Ustrs e ownership. Acoplar expansão por demanda/lacuna residual e deformação sem inserir intermediárias por mero contato.
3. **Fechar o ciclo PCRT→Uint→Upro.** Convergência efetiva solicita nascimento; ownership/capacidade e volume livre de todo o Sdom; ligação material e aceite; referência constitutiva alimenta integração local; reforço/estabilidade, confiança, dessincronia e poda pelas regras já aprovadas. Nenhuma Uint ou representação pré-instalada.
4. **Completar o motor integrado.** Acrescentar eventos físicos de transdução, crescimento e dispersão à mesma agenda; representar fronteiras/ocupação de todas as unidades, checkpoint e restauração causal com estado material, identidades, sinais e prazos. Auditoria de overflow, quantização, igualdade debug/release/reexecução e separação PCRT/dinâmica de acesso.
5. **Congelar e iniciar V21 oficial.** Primeiro marco: representação constituída e utilizada efetivamente antes do referente. Depois, série de estímulos musicais e voz, diferentes intérpretes, obras, transposição, preparação de campo, acesso endógeno, generalização/abstração e tempo de processamento. Não alterar regras durante a campanha para produzir resultado favorável.

Pontos abertos de regra física ainda devem ser resolvidos explicitamente, não por conveniência: critério de ownership pelo centro ou soma integral (pergunta já apresentada), dispersão químico-funcional/recepção, ocupação em conflito simultâneo e política de arredondamento temporal geométrico versus teto por pm. A área de influência não é via de transporte. Nenhum teste oficial V21 iniciado.
