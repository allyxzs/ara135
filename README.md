<p align="center"><img src="assets/demo.gif" alt="ARA 135 Ensino para Crianças em ação: cartões coloridos de conceitos" width="820"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 135" width="96"></p>

<h1 align="center">ARA 135 — Ensino para Crianças</h1>

<p align="center"><b>Conceitos difíceis explicados para os pequenos, em camadas por idade.</b></p>

<p align="center">Família ARA 1xx · Fundamentos &amp; Aprendizado · Rust (sem crates externas) · 127.0.0.1:1350</p>

## O que faz

Escolha um conceito e a idade da criança e receba a explicação na camada
certa — **4–6, 7–9 ou 10–12 anos** — sempre com **analogia** ("a folha é uma
panelinha verde"), **exemplo** concreto, **curiosidade**, **atividade
segura** para fazer junto e um **quiz** de 3 perguntas com retorno imediato.

Catálogo com 8 conceitos e 24 perguntas de quiz:

| Conceito | Área | Conceito | Área |
|---|---|---|---|
| Gravidade | Física | Eletricidade | Física |
| Fotossíntese | Natureza | Vulcões | Terra |
| Frações | Matemática | Sistema Solar | Espaço |
| Ciclo da Água | Natureza | Corpo Humano | Natureza |

As atividades são pensadas para serem seguras e feitas com um adulto por
perto (nada de tomada: o circuito é com pilha, o vulcão é de bicarbonato).

## Demonstração (saída real, conferida)

```text
$ ./bin/ara135 demo
ARA 135 Ensino para Crianças — demonstração offline (referência 2026-12-16)
Catálogo: 8 conceitos · 24 perguntas de quiz

== Gravidade (Física) para 8 anos ==
Gravidade é a força que atrai os objetos uns para os outros. A Terra é tão grande que a gravidade dela puxa você, o mar e até a Lua.
Analogia: Pense numa cama elástica com uma bola pesada no meio: bolinhas menores rolam em volta dela, como a Lua em volta da Terra.
Exemplo: A Lua não cai na Terra porque está girando rápido ao redor dela — está sempre caindo, mas errando o chão.
Curiosidade: Se você pulasse num buraco que atravessasse a Terra, levaria cerca de 42 minutos para chegar ao outro lado — só com a gravidade!
Atividade segura: Solte ao mesmo tempo uma folha de papel aberta e uma amassada em bolinha: qual cai primeiro? Por quê?

Quiz:
 1. Por que a bola cai no chão quando soltamos? → A gravidade da Terra puxa
 2. Na Lua, seu peso seria… → Menor
 3. Por que a Lua não cai na Terra? → Gira ao redor em órbita
```

<p align="center"><img src="assets/print.png" alt="Interface do ARA 135: azul-noite com cartões grandes coloridos" width="820"></p>

<p align="center"><img src="assets/grafico.svg" alt="Gráfico de conceitos por área gerado pelo próprio código" width="820"></p>

## Como rodar

Requer Rust/cargo. Sem crates externas: nada é baixado.

```sh
./bin/ara135 demo                                # demonstração offline
./bin/ara135 lista                               # catálogo em JSON
./bin/ara135 explicar fracoes --idade 5          # camada 4–6 anos + quiz
./bin/ara135 conceito exemplo/conceito-exemplo.json
./bin/ara135 grafico assets/grafico.svg          # gráfico determinístico
./bin/ara135 serve                               # http://127.0.0.1:1350
make check                                       # testes + diff do gráfico + demo + exemplo
```

Na interface web (azul-noite escuro, cartões grandes arredondados, um acento
neon colorido por conceito), as pílulas de idade trocam a camada da
explicação na hora e o quiz marca acertos e erros com a explicação de cada
resposta.

## API local

| Rota | Descrição |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara135","porta":1350}` |
| `GET /api/demo` | catálogo + exemplo (gravidade, 8 anos) |
| `GET /api/conceitos` | catálogo de conceitos |
| `POST /api/explicar` | corpo `{"conceito":"vulcoes","idade":5}` → camada, analogia, exemplo, curiosidade, atividade e quiz |

## Testes

```sh
cargo test   # ou: make test
```

Cobrem o catálogo completo (3 camadas e 3 perguntas por conceito), as
faixas de idade, busca, mudança de explicação por idade, demo/gráfico
determinísticos, o JSON mínimo e o servidor (health, página, demo, POST e
erros).

## Privacidade

Local e privado por desenho: o servidor escuta só em `127.0.0.1:1350`, sem
CDN, telemetria ou chamadas externas. Nada sobre a criança é coletado ou
gravado.

## Estrutura

```text
src/nucleo.rs    catálogo de conceitos, camadas por idade e quiz
src/lib.rs       serialização JSON, demo
src/grafico.rs   grafico.svg gerado pelo próprio código
src/web.rs       interface de cartões coloridos (azul-noite)
src/json.rs      JSON mínimo só com stdlib
src/main.rs      CLI + servidor HTTP local
exemplo/         conceito-exemplo.json (ciclo da água, 8 anos)
tools/           make_assets.py (logo, print e demo.gif com PIL)
```

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
