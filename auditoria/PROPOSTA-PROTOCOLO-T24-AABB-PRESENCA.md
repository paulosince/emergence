# Proposta de protocolo · T24 · AABB de presença

**Data:** 19/12/2026 · **Estado:** proposta do assistente, **aguarda decisão de Paulo** (nada implementado).
**Definição no plano** (`PLANO-TESTES-REFATORACAO.md`, branch `auditoria/arquitetura-v20`): "Incluir corpo, ramos e expansões relevantes; atualizar ao nascer, crescer, mover, podar ou desaparecer, sem falsos negativos." Princípio do plano: "Presença e influência por AABB conservadores".

AABB (*axis-aligned bounding box*): caixa alinhada aos eixos x, y e z que contém um corpo. Serve de filtro rápido: se duas caixas não se tocam, os corpos não se tocam. Uma interseção de caixas é só **candidata** a contato; quem decide é o predicado exato (E2, T21/T22).

## 1. O que a T24 precisa demonstrar
1. **Contenção:** em todo instante, a caixa de cada corpo contém o corpo inteiro (geometria exata).
2. **Zero falsos negativos:** todo par de corpos que se toca ou se sobrepõe na geometria exata tem caixas que se tocam.
3. **Sem presença fantasma:** depois de podar ou desaparecer, não sobra caixa; antes de nascer, não existe caixa. Nada surge ou some sem o evento que o causa.
4. **Atualização local:** cada evento atualiza só as caixas do corpo afetado e de quem o contém (ramo → Upro → unidade), sem varrer o resto.
5. **Caracterização (sem meta):** quanto as caixas são folgadas (falsos positivos, volume da caixa ÷ volume do corpo) e quanto custa cada atualização.

## 2. Corpos e eventos (a partir das decisões vigentes)

| Corpo | Forma proposta | Eventos que mudam a caixa | Valor de tamanho |
|---|---|---|---|
| Uint (soma) | esfera | nascer (Pcrt; criação pela Ustr, S-50), desaparecer (S-53) | **em aberto** |
| Upro e ramos (Tiamat) | sequência de segmentos com raio (cápsulas) | nascer, crescer pela ponta (entre a basal de 0,8 µm/min e o teto de 58 µm/h, S-04 e S-10), dividir, podar (estabilidade zero) | raio **em aberto** |
| Filopódio | segmento de 3 µm a partir da ponta (S-39), 1 a 6 por exploração (S-42), direção sorteada (S-40), dura 5–10 min (S-41) | estender, recolher, recolher todos após aceite | espessura **em aberto** |
| Ustr | corpo + território esférico de 50 µm (S-62); o território é presença (decisão de Paulo, 19/12) | nascer (rede inicial; criação por Ustr, S-59) | corpo **em aberto** |
| Cpro | invólucro de um conjunto de Upros | acompanha as Upros que contém | derivado |

"Mover": nas decisões vigentes nenhuma unidade se desloca inteira; o que muda de lugar é a ponta (crescimento) e os filopódios. Se houver movimento de unidade, entra quando for decidido.

## 3. Bancada proposta (mesmo padrão do T23)
- **Oráculo em Python** com números racionais exatos: gera histórias de eventos com semente registrada e calcula, a cada evento, a geometria exata e os pares que se tocam.
- **Implementação em Rust** das caixas e da atualização por evento, em inteiros, com arredondamento das caixas **para fora** (mínimo para baixo, máximo para cima). Isso só pode gerar falso positivo, nunca falso negativo, e não decide contato: o contato continua com o predicado exato.
- **Constantes** lidas de `settings.rs` (sem números novos no código da bancada).
- **Execução só no GitHub Actions**, x86 e ARM, release e com verificação de estouro, como no T23.
- **Verificações:** contenção, zero falsos negativos, zero caixas fantasma, igualdade de traços entre máquinas; falsos positivos e custo só como caracterização.
- **Herança do T23:** onde a penetração for menor que a unidade de espaço, registrar o caso como **incapacidade da implementação** em vez de decidir (questão 2 do T23). A T24 mede quantos casos caem nessa zona.

## 4. Decisões pedidas a Paulo
1. **Tamanhos dos corpos** (Uint, raio da Upro, espessura do filopódio, corpo da Ustr): Paulo pediu a pesquisa no NB (19/12/2026). Levantamento em [literatura-tamanhos-2026-12-19.md](../docs/literatura-tamanhos-2026-12-19.md). **Escolha em aberto.**
2. **O território da Ustr (50 µm):** decidido por Paulo (19/12/2026), **é presença** e entra na T24. No NB, o território é ocupado pelos processos do astrócito (Bushong 2002).
3. **Branch:** decidido por Paulo (19/12/2026), branch nova `claude/t24-aabb-presenca`, criada a partir de `claude/t23-resolucao`.
