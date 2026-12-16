# ARA 205 · Escuta Ativa

![Demonstração do ARA 205](assets/demo.gif)

<p align="center"><img src="assets/logo.svg" width="120" alt="Logo do ARA 205"></p>

> **Ouvir, resumir e confirmar entendimento.** Cole a conversa e receba temas, compromissos, pendências, nota de escuta e a frase pronta para confirmar: “Se entendi bem… É isso?”

O ARA 205 é um agente **local e privado** da família ARA (Comunicação & Comunidades). Roda só na sua máquina, em `127.0.0.1:2050`, sem rede externa, sem CDN, sem telemetria e sem nenhuma crate externa — só a biblioteca padrão do Rust (inclusive o parser JSON é próprio). A conversa que você cola não sai do seu computador.

## O que ele faz

- **Temas mais ouvidos**: frequência de palavras significativas (com lista de paradas em português), exibidos como pílulas.
- **Clima da conversa** (positivo × tenso/preocupado × equilibrado) por léxico de sentimentos, e **participação** de cada pessoa (% das palavras) para enxergar quem falou quase tudo.
- **Compromissos detectados** (“eu envio…”, “fica comigo”, “eu vou…”) e **pendências** (“precisamos decidir…”, “em aberto”) — espelhamentos (“resumindo…”) não contam duas vezes.
- **Nota de escuta** (0–100): perguntas abertas, reflexões (“se entendi bem…”), equilíbrio de fala e fechamento com compromisso.
- **Resumo + frase de confirmação** prontos para falar em voz alta e deixar a outra pessoa corrigir.
- **Segredos mascarados**: senha/token na conversa são escondidos (`•••`) em toda a saída.
- **Página preta com coral/vermelho neon**: ondas de áudio desenhadas e animadas, balões de resumo e pílulas de tema.

![Print da interface](assets/print.png)

![Gráfico dos temas da demo](assets/grafico.svg)

## Exemplo conferido (demo)

```console
$ ./bin/ara205 demo
Demo determinística (dados fictícios, referência fixa 2026-12-16)

ARA 205 · Escuta Ativa — 6 fala(s), 100 palavra(s)
Nota de escuta: 94/100 · Clima: equilibrado (positivos 2, negativos 2)
Participação: Bruno 56% · Ana 44%
Temas: dados (5), relatório (5), vendas (4), prazo (3), planilha (2)
Perguntas abertas: 2 · fechadas: 1 · reflexões: 2
Compromissos:
  - Ana: Eu vou preparar a estrutura do relatório hoje
  - Bruno: Eu envio os dados de vendas na terça à tarde, fica comigo
Pendências:
  - Ana: Ainda precisamos decidir quem apresenta o relatório para a diretoria
Resumo: Conversa com 6 fala(s) e 100 palavra(s). Temas centrais: dados, relatório, vendas, prazo, planilha. Clima equilibrado. 2 compromisso(s) e 1 pendência(s).
Confirmação sugerida: Se entendi bem, os pontos centrais são: dados, relatório, vendas, prazo, planilha. Ficou combinado: Ana: Eu vou preparar a estrutura do relatório hoje; Bruno: Eu envio os dados de vendas na terça à tarde, fica comigo. Ainda em aberto: Ana: Ainda precisamos decidir quem apresenta o relatório para a diretoria. É isso? Me corrige onde eu entendi errado.
Sugestões:
  - escuta redonda: confirme o resumo em voz alta e agradeça
Segredos mascarados: 0
```

## Como rodar

Requer Rust/cargo (zero crates para baixar).

```console
./bin/ara205 demo                          # demonstração offline
./bin/ara205 resumir exemplo/escuta.json   # resume {"falas":[{"quem","texto"},...]}
./bin/ara205 grafico assets/grafico.svg    # regenera o gráfico (determinístico)
./bin/ara205 serve                         # página em http://127.0.0.1:2050
./bin/ara205 --version
make check                                 # testes + gráfico byte a byte + demo + exemplo
```

## API local (JSON)

| Rota | Descrição |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara205","porta":2050}` |
| `GET /api/demo` | resumo da conversa de demonstração |
| `POST /api/resumir` | corpo `{"falas":[{"quem","texto"},...]}` → temas, clima, compromissos, pendências, nota, resumo e confirmação |

## Testes

6 testes de integração (`cargo test`): temas/compromissos/confirmação da demo, perguntas e reflexões na nota, mascaramento, vazio e determinismo, parser JSON e servidor de verdade em porta efêmera (health, demo, POST, JSON ruim, página). CI em `ubuntu-24.04` roda testes, demo, exemplo e confere o gráfico byte a byte.

## Privacidade e limites honestos

- Análise 100% local: nenhuma conversa é gravada ou enviada; cole só o que você pode ter consigo.
- Temas, clima e nota são heurísticas de texto em português — um espelho para você confirmar com a pessoa, não uma leitura da mente dela. A confirmação (“É isso? Me corrige…”) é justamente a parte mais importante.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
