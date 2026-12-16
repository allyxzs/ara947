# ARA 947 — Privacidade Diferencial

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo ARA 947">

**Aprender com os dados sem expor ninguém: o véu de renda sobre a multidão.**

Consultas agregadas sobre dados fictícios com **ruído de Laplace** (seed fixa) e **orçamento de privacidade épsilon** que recusa consulta quando o orçamento acaba. Local e privado, em Rust só com a biblioteca padrão. Simulação rotulada e modelo didático — não é uma implementação auditada de privacidade diferencial.

![print do véu sobre a multidão](assets/print.png)

## O que faz

- **Mecanismo de Laplace**: ruído proporcional a sensibilidade/ε, gerado por RNG determinístico próprio (xorshift64*, sem crates).
- **Sensibilidades honestas**: contagem = 1, soma com clamp = teto, média com clamp = teto/n. O clamp é o que torna a sensibilidade finita.
- **Orçamento épsilon com composição sequencial**: cada consulta gasta; estourou, a consulta é recusada com o motivo.
- **Um indivíduo não muda o resultado**: a demo compara a média com todos e sem uma pessoa — a diferença (0,05) é muito menor que o ruído típico.
- **Interface-objeto**: véu de renda creme sobre 40 silhuetas (uma em vermelho); levante o véu, ajuste o ε num controle deslizante e consulte a média com ruído.
- **Gráfico determinístico** real × publicado por consulta, gerado pelo próprio código.

![grafico](assets/grafico.svg)

## Demo (saída real, determinística e offline)

```console
$ ./bin/ara947 demo
ARA 947 — Privacidade Diferencial
SIMULAÇÃO ROTULADA — 400 idades fictícias, ruído de Laplace com seed fixa 947
  contagem  real   400.00 → publicado   401.16  (ruído +1.16, ε=0.5, sensibilidade 1.00, escala 2.00)
  media     real    48.62 → publicado    49.64  (ruído +1.02, ε=0.5, sensibilidade 0.25, escala 0.50)
  soma      real  19448.00 → publicado  19232.18  (ruído -215.82, ε=0.5, sensibilidade 100.00, escala 200.00)
Orçamento: gasto ε=1.5 de 2.0
Consulta extra de ε=1.0 recusada: orçamento de privacidade insuficiente: restam 0.50, consulta pede 1.00
Um indivíduo a menos: média 48.62 → 48.67 (diferença de 0.05, menor que o ruído típico)
```

Repare: ε menor = mais ruído = mais privacidade e menos precisão; a soma sofre muito mais ruído que a média porque a sensibilidade dela é o teto inteiro.

## Como rodar

Requer Rust (cargo). Zero crates externas.

```console
./bin/ara947 demo                             # três consultas + uma recusada
./bin/ara947 consultar exemplo/consulta.json  # consulta JSON sua
./bin/ara947 grafico assets/grafico.svg       # regenera o gráfico (byte a byte)
./bin/ara947 serve                            # véu web em http://127.0.0.1:9470
make check                                    # testes + gráfico + demo + exemplo
```

Formato do JSON: `{"tipo": "contagem|soma|media", "epsilon": 0.5, "epsilon_total": 2.0, "teto": 100, "valores": [...]}` — sem `valores`, usa as idades fictícias da demo. Veja `exemplo/consulta.json`.

## API local (só 127.0.0.1:9470)

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara947","porta":9470}` |
| `GET /api/demo` | as três respostas, a recusa e o efeito de um indivíduo |
| `POST /api/consultar` | `{"tipo": "media", "epsilon": 0.5}` → valor publicado com ruído |

## Testes

```console
cargo test   # 6 testes: RNG/Laplace determinísticos, orçamento, sensibilidades
             # e clamp, demo com recusa, JSON e servidor HTTP
```

## Privacidade e limites honestos

- Roda só na sua máquina (`127.0.0.1`), sem rede externa, sem CDN, sem telemetria.
- **Simulação rotulada**: as 400 idades são fictícias e a seed é fixa para a demo ser reproduzível — em produção, o ruído precisa ser imprevisível.
- Privacidade diferencial de verdade exige análise formal (composição, ponto flutuante, escolha de ε) e revisão especializada. Este agente ensina o mecanismo; não o use para publicar dados reais de pessoas.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
