# V0.19 — Rodada final (podas): registro da execução

**02/12/2026.** Autorizada pelo responsável ("Prossiga e rode", 16:10). Regras em [decisoes-rodada-final-podas.md](decisoes-rodada-final-podas.md); orientação da Clara em [orientacao-ultima-rodada-podas.md](orientacao-ultima-rodada-podas.md).

- **Código congelado:** `4571aff` (ramo `claude/v19`). Testes dos casos mínimos: 14/14; Tiamat idêntico; fumaça de identidade idêntica à rodada 7.
- **Estímulos:** a mesma sequência da rodada 7, completa (Alciatore → Baiocchi → Kolodin → Coleman → Chaconne até 184 s), conferida por `estimulos/SHA256SUMS`.
- **Configurações:** Volumétrica encurtada (`compacta263`) e Volumétrica não encurtada (`compacta790`).
- **Condições:**
  - **Tudo:** `V19_CORR=territorio,integracao,marca,ocupacao,glia,tiamat,estabilidade,poda_ramos,poda_uint,poda_glia`
  - **Só Upro/ramos:** `V19_CORR=territorio,integracao,marca,ocupacao,glia,tiamat,estabilidade,poda_ramos`
  - **Referência:** rodada 7 (sem poda). Mistura declarada: estabilidade, plasticidade por classe e o dia no relógio agem também sem poda [R 2b].
- **Intervalos:** 4 (depois das apresentações 1 a 4), cada um com 1 dia no relógio do motor; silêncio de 60 s entre as obras, como antes (som ambiente fica para a V0.20).
- **Execução:** na nuvem, 2 braços por vez, em pedaços retomados (`V19_LIMITE`); script `motor/rodar-final.sh`.
- **O que será relatado, sem leitura:** contadores de cada intervalo (avaliados, podados, Upros que saíram, pares desfeitos, Uints e Ustr podadas, classes); populações por apresentação; a observação "dispara sem eferente"; as medidas da rodada 7 (Previsão 1, 2(a)–(c), controle de especificidade) com os mesmos scripts, para comparação.
- **Previsões:** nenhuma fixada nesta execução. O veredito por pergunta (orientação da Clara, item 5) fica para a leitura do responsável com a Clara.
- **Limitações declaradas:** sem interocepção, marca-passos nem atividade interna; sem atividade espontânea nas fibras; silêncio absoluto entre as obras; confiança como coatividade com a saída (o motor não tem probabilidade de liberação); remoção feita só no intervalo (a da vigília fica fora).
