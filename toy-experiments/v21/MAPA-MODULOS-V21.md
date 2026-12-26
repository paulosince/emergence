# V21 · Mapa dos módulos Rust

> **Estado:** proposta da V21, aguardando a revisão do Paulo Rogério da Silva (26/12/2026). Nada aqui está aprovado nem implementado. Os itens marcados como pendentes são decisões dele. Espelho, em Markdown, do documento de revisão: https://claude.ai/artifact/CrP7hWNsaGkqa6JcvZJYiJ

Requisitos: [REQUISITOS-V21.md](REQUISITOS-V21.md).

São 17 módulos em quatro camadas. Quinze já existem no motor da madrugada; oito deles ficam como estão, sete mudam, e dois são novos (o Ambiente e a Saída à interface). O Espaço da madrugada, que desenhava o núcleo como elipsoide de camundongo, sai e é substituído pelo Ambiente.

```mermaid
flowchart TB
  subgraph fora["Vem de fora do motor"]
    borda["Borda da V18<br/>incidências do som"]:::fora
    v20["Arquivos da V20<br/>sala, cabeça, núcleos"]:::fora
    conf["Arquivos .conf<br/>uma regra por linha"]:::fora
  end
  subgraph base["Base"]
    configuracao["Configuração<br/>existe, fica"]
    quanta["Quanta<br/>existe, fica"]
    ambiente["Ambiente<br/>novo"]:::novo
    indice["Índice e agenda<br/>existe, fica"]
  end
  subgraph estruturas["Estruturas do mundo"]
    entrada["Entrada<br/>muda: sem placa"]:::muda
    ustr["Ustr e rede<br/>muda: Ustrs da V20"]:::muda
    sinais["Sinais<br/>existe, fica"]
    conducao["Condução<br/>existe, fica"]
  end
  subgraph regras["Regras de constituição"]
    upro["Upro<br/>muda: desvio pendente"]:::muda
    filopodios["Filopódios<br/>existe, fica"]
    criacao["Criação de Uint<br/>muda: lugar pendente"]:::muda
    aceite["Aceite<br/>existe, fica"]
    uint["Uint<br/>muda: limiar pendente"]:::muda
    estabilidade["Estabilidade<br/>existe, fica"]
  end
  subgraph saidas["Saídas"]
    protocolo["Protocolo<br/>muda: pendente"]:::muda
    registro["Registro<br/>muda: tempos e trilha"]:::muda
    saida["Saída à interface<br/>novo"]:::novo
    interface["Interface da V20<br/>bancada da V20"]:::fora
  end
  fora --> base --> estruturas --> regras --> saidas
  saida --> interface
  classDef novo fill:#dbeafe,stroke:#2563eb,stroke-width:2px
  classDef muda fill:#fef3c7,stroke:#d97706
  classDef fora stroke-dasharray: 4 4
```

Legenda: azul = novo; amarelo = existe e muda; tracejado = fora do motor; sem cor = existe e fica.

Cada camada usa as de cima. Nenhum módulo com pendente é escrito antes da resposta do Paulo.

| Módulo | O que faz | Usa | Regras e arquivo de configuração | Onde encosta no ambiente | Estado |
| --- | --- | --- | --- | --- | --- |
| Configuração | Lê os arquivos de configuração e recusa chave faltando, chave sobrando ou linha sem fonte | — | Todos os `.conf` | — | Existe, fica |
| Quanta | Converte medidas em quanta e ticks inteiros; geometria inteira exata; sorteio com semente | Configuração | Mundo feito de quanta (S-73); `quanta.conf` | — | Existe, fica |
| Ambiente | Lê sala, cabeça, regiões, núcleos e cóclea; converte milímetros em quanta; diz em que região está um ponto | Configuração, Quanta | Novo `ambiente.conf` com o caminho e a impressão digital de cada arquivo | `mapa-sdom.json`, `sala-v20.4.json`, geometria da cóclea | Novo |
| Índice e agenda | Acha as peças perto de um ponto e põe os acontecimentos em ordem de tempo | Quanta | Desempate do Paulo; `protocolo.conf` | — | Existe, fica |
| Entrada | Recebe as incidências da borda da V18 e entrega cada uma por uma Utrd à sua Upro | Ambiente, Índice | Utrd liga só a Upro (S-60); `entrada.conf` | Pontos da cóclea; caminho até o núcleo pendente | Muda: sai a placa de entrada |
| Ustr e rede | Carrega as Ustrs já sorteadas, liga as que se sobrepõem, passa o sinal pela rede | Ambiente, Índice | S-11, S-36, S-37, S-58, S-59, S-61 a S-65, S-72; `ustr.conf` | `ustr-iniciais.js` e `contatos-ustr.js` | Muda: sai a rede regular |
| Sinais | Fixa a marca na primeira emissão e leva a captação pelas Ustrs | Ustr e rede | S-14 a S-16, S-49; `sinais.conf` | — | Existe, fica |
| Condução | Calcula o atraso da ligação pelo comprimento, a 0,37 m/s | Quanta | S-74; `conducao.conf` | — | Existe, fica |
| Upro | Cresce, encosta, desvia, desempata, divide e regride | Sinais, Ustr, Índice | S-04 a S-13, S-69, S-70, palavras do Paulo de 25/12; `upro.conf` | Sai do núcleo coclear (registro) | Muda: desvio e divisão pendentes |
| Filopódios | Explora com tentativas sorteadas com semente | Upro | S-38 a S-42, S-71; `filopodio.conf` | — | Existe, fica |
| Criação de Uint | Cria Uint pela rede de Ustr quando ninguém atende | Ustr, Sinais | S-50 a S-55, S-68; `criacao.conf` | Posições das Ustrs da V20 | Muda: lugar da Uint nova pendente |
| Aceite | Decide sim ou não na janela de 100 ms e dá a estabilidade inicial | Sinais | S-03, S-09, S-43 a S-49, S-66; `aceite.conf` | — | Existe, fica |
| Uint | Integra chegadas de origens diferentes e dispara | Aceite, Condução | Palavras do Paulo de nov/2026 e 25/12; `uint.conf` | — | Muda: janela e limiar pendentes |
| Estabilidade | Reforça e decai as ligações pelas três classes | Uint | S-19 a S-35; `estabilidade.conf` | — | Existe, fica |
| Protocolo | Decide quantas audições e quando | Entrada | `protocolo.conf` | — | Muda: pendente |
| Registro | Grava contatos, desvios, aceites, saídas do núcleo, pontas sem Uint, os tempos separados e a trilha de cada unidade | Todos | `registro.conf` | Regiões do atlas | Muda: tempos e trilha |
| Saída à interface | Escreve a rodada no formato que a bancada da V20 já lê | Registro | `interface.conf` | `bancada-v20/replay.js` | Novo |
