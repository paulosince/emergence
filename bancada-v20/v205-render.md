# V20.5 · Feixes pelo traçado

Esta versão desenha outra superfície sobre o replay compacto auditado da V20.4. Não executa a PCRT, não muda a janela, as Upros, os caminhos ou os seus tempos, nem representa evidência de ramificação de uma Upro.

A grade cobre as trilhas por ouvido. A ocupação é marcada pelas amostras e por interpolação entre amostras consecutivas da mesma trilha. Um núcleo visual local suaviza o campo: trajetórias vizinhas ficam no mesmo volume, e só aparecem contornos separados onde existir espaço no próprio registro à escala da visualização. Não há árvore nem contagem de saídas por nível; a espessura vem da extensão da seção ocupada. A superfície é uma isosuperfície com iluminação ciano, cortada pelo primeiro tempo observado na vizinhança, uma aproximação visual que não substitui os tempos por trajetória. O limiar e a resolução são parâmetros de renderização, não parâmetros da PCRT.

Em **Inspecionar Upros** a geometria e o relógio da V20.4 continuam os mesmos. A V20.4 permanece selecionável para comparar o desenho anterior. Se o registro não se separar, a V20.5 não desenha uma abertura artificial.
