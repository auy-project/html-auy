# 00 — Plano AIOA (rascunho)

> Status: rascunho, não é contrato; `MODULE.md` e `docs/design/` existentes continuam sendo fonte normativa.
>
> **Atualização 2026-12-21:** a release oficial desta rodada é `0.2.3`; as menções a `0.3.0` e a
> “versão pendente” abaixo descrevem a proposta original deste rascunho e ficam preservadas como
> registro histórico. O `CHANGELOG.md` é a fonte do que entrou em `0.2.3`.

Este arquivo levanta, investiga e propõe decisões para a adesão de `html-auy` à filosofia AIOA.
Ele não cria contrato, gate, ADR ou versão nova. Em conflito, valem `MODULE.md:1-112`,
`docs/design/*.md` e `docs/adr/*.md`. Critério de referência: `../AIOA-thesis/AGENTS.md:172-193`.

## 1. Estado atual frente ao critério de pronto AIOA

| Item | O que já passa / existe | O que ainda não é selo de pronto |
|---|---|---|
| Unidade, dono, token e fronteira | Raiz e três crates têm manifesto com `id`, `token`, `owner`, contrato, comandos e invariantes (`MODULE.md:1-25`, `MODULE.md:32-89`, `crates/html-auy/MODULE.md:1-131`); `token.unique`/`manifest.all` comparam os quatro (`repo:69-79`, `repo:182-195`). | `owner: st-all-one` é uma conta, não papel com sucessão declarada; as três costuras (relógio/id, integração consumidor↔navegador, adicional) não estão nomeadas com `swap|fake|failure`, dono e gatilho (`../AIOA-thesis/AGENTS.md:70`). |
| Contrato, caso de uso, mundo e prova | Contrato público e invariantes em `MODULE.md:7-25` e `MODULE.md:32-89`; fronteira de aplicação em `docs/design/20-fronteira-de-aplicacao.md`; testes colocalizados exigidos por `repo:93`. | As oito perguntas e os cinco arquivos que as respondem não estão mapeados em um único índice declarado; `read_first` hoje lista quatro arquivos (`MODULE.md:27-31`). |
| Gates e único sinal de pronto | `./repo verify module=html-auy --strict` é o único sinal (`AGENTS.md:49-60`, `MODULE.md:21-26`), com gates em ordem fixa de `manifest.valid` a `secrets.absent` e `supply.chain` condicional (`repo:263-292`), envelope JSON e erro com `code/message/reproduce/hint/retryable` (`repo:111-151`, `MODULE.md:75-77`). | Duas execuções verdes consecutivas são critério da tese (`../AIOA-thesis/AGENTS.md:176`, `186-187`) e protocolo registrado em `docs/evidence/agent/README.md:13-17`; este rascunho não registra execução. |
| Golden e derivação | Preview do portal é golden derivado, com sidecar de oito chaves (`MODULE.md:99-100`, `docs/design/29-semantica-e-gates.md:113-118`); `./repo gen --check` fiscaliza tabela, preview e índice (`README.md:154-173`, `repo:314-322`); ADR 0012 registra a decisão (`docs/adr/README.md:87`). | Golden cobre o preview versionado, não `cdn.manifest.json` nem `integrity` (§7). |
| Determinismo e ausência de camada paralela | `determinism.injected` proíbe relógio, `rand`, ambiente e `HashMap` no núcleo (`repo:131-133`); bytes canônicos são contrato (`AGENTS.md:91-105`, `MODULE.md:83-86`); `SemanticNode` é base única, sem `a11y.*` (`AGENTS.md:59`, `MODULE.md:66-74`, `109`). | Nenhuma verificação interna prova uso real, contraste composto ou ataque (`docs/design/29-semantica-e-gates.md:120-124`). |
| Orçamentos | `ctx --brief` é orçado a 12.288 bytes e termina no comando de prova (`repo:220-249`); limite de cinco arquivos e `verify < 60 s` vêm da tese (`../AIOA-thesis/AGENTS.md:174-180`). | `verify < 60 s` é limite normativo, ainda sem medição versionada neste repositório; o protocolo só prevê registrar `verification_latency_ms` (`docs/design/29-semantica-e-gates.md:82-86`). |
| ADR ligada ao diff | 17 ADRs aceitos, incluindo 0013 (SRI), 0015 (PWA), 0016 (instalação bloqueada) e 0017 (`docs/adr/README.md:74-92`); `adr.linked` fiscaliza presença e rastreabilidade (`repo:197-202`). | Toda decisão nova desta seção precisa de ADR no mesmo diff, não de alteração retroativa de ADR aceita (`docs/adr/README.md:25-39`). |
| Erro estruturado | Ferramentas com `--json`, envelope e exits canônicos (`docs/design/29-semantica-e-gates.md:75-86`, `repo:3`, `repo:111-151`). | `agent.measure` e `evidence.semantic` aparecem como `skip` honesto, não como aprovação (`repo:153-175`). |

## 2. O que ainda precisa ser LEVANTADO

1. **Versão pendente.** `CHANGELOG.md:16-21` registra a quebra de construtores de asset e diz que o minor `0.3.0` está pendente; `README.md:9-10` e `README.md:16-19` ainda descrevem `0.2`. Levantar a linha de release: `docs/design/11-estabilidade.md` e o workflow de release são a autoridade (`AGENTS.md:138-144`).
2. **Cadeia SRI completa.** Levantar quem gera `cdn.manifest.json`, onde o digest `sha384`/`sha256` é escrito e como ele chega a `Integrity`; hoje a constante `SRI_FROM_BUILD` é responsabilidade do build do consumidor e é versionada com o artefato (`docs/adr/0013-sri-em-assets.md:22-24`, `docs/design/07-js-e-assets.md:224-231`, `../FRAMEWORK/docs/design/03-cdn-e-edge.md:84`).
3. **U2 e sua fronteira.** Levantar a exigência exata de instalação PWA e o que o navegador pode ou não prometer: `../FRAMEWORK/docs/design/02-limitacoes-upstream.md:17`, `docs/adr/0015-pwa-tipada.md:27` e `docs/adr/0016-instalacao-pwa-bloqueada.md:6-22`.
4. **Compatibilidade real de `Partial`/`Swap`.** Levantar o contrato tipado (`crates/html-auy/src/response.rs:12-48`, `docs/design/07-js-e-assets.md:170-182`) e o que o adaptador do consumidor precisa provar em OOB, `<hx-partial>` e `axe` pós-swap (`docs/design/07-js-e-assets.md:165`, `263-265`).
5. **Instrumentação e evidência humana.** Levantar o estado exato de `python3 tools/agent_measure.py validate` (`measure.absent`, exit 3) e de `python3 tools/semantic_evidence.py validate` (`pending/manual`) em `docs/evidence/agent/README.md:5-19`, `MODULE.md:81-86` e `docs/design/29-semantica-e-gates.md:99-106`.
6. **Janela do agente sem memória.** Levantar as oito perguntas e cinco arquivos exigidos pela tese (`../AIOA-thesis/AGENTS.md:15-24`, `174-186`) contra `MODULE.md:27-31` e `docs/README.md:1-25`, sem duplicar manifesto.
7. **Custo do loop.** Levantar tempo de `ctx`, teste e duas execuções de `verify --strict`, mais `ctx_bytes`, com instrumento, commit e população declarados (`../AIOA-thesis/AGENTS.md:172-180`, `docs/evidence/agent/README.md:13-17`).

## 3. O que precisa ser INVESTIGADO

- **Gerador ausente:** confirmar que `./repo gen --check` cobre apenas `table.rs`, preview e `index.json` (`repo:314-322`), enquanto `cdn.manifest.json` e `integrity` dependem de `auy gen` (`../FRAMEWORK/docs/design/03-cdn-e-edge.md:84`, `../FRAMEWORK/docs/design/04-ecossistema.md:39`). Investigar o contrato de entrada e saída do gerador antes de prometer prova.
- **Digest versionado:** investigar a falha em runtime de um digest desatualizado e a ressalva `use-credentials` com `Access-Control-Allow-Origin: *` (`docs/adr/0013-sri-em-assets.md:22-29`); determinar se o consumidor consegue reproduzir a falha com erro acionável, ou se fica só como pendência declarada.
- **Reabertura de U2:** investigar se existe alguma forma de affordance tipada sem `<script>` inline, `on*`, handler gerado, dependência normal ou promessa falsa de `beforeinstallprompt` (`AGENTS.md:93-105`, `docs/adr/0016-instalacao-pwa-bloqueada.md:8-38`). Hipótese de partida: não existe sem mudar as regras duras; não improvisar workaround.
- **`Partial`/`Swap` na prática:** investigar se a ordem de `updates()`, `MainSwap::Keep`, `Swap::None`, `select`/`reselect` e o foco pós-swap sobrevivem ao adaptador real (`docs/design/07-js-e-assets.md:170-182`, `crates/html-auy/src/response.rs:14-48`), inclusive o comportamento descrito como contraexemplo em `docs/design/18-aprendizados/htmx-4.md:44`.
- **Medição honesta:** investigar por que `agent.measure` é `skip` e se o protocolo externo consegue produzir `output_tokens` do provedor, `correct_decisions` julgado fora do agente, `git_sha`, `image_digest` e `runtime` sem autorrelato (`MODULE.md:84-86`, `docs/evidence/agent/README.md:7-19`, `docs/design/29-semantica-e-gates.md:82-86`).
- **Amostragem com pessoas:** investigar qual população, tecnologia assistiva, tarefa e divergência precisam ser registradas para que `evidence.semantic` saia de `pending` sem inventar participante (`MODULE.md:81-83`, `docs/design/29-semantica-e-gates.md:99-106`).
- **Teste de remoção:** investigar, para cada gate candidato, o que muda em diff, erro e custo quando ele é desligado (`MODULE.md:99`, `docs/design/29-semantica-e-gates.md:108-111`); o golden já tem prova de remoção com cópia modificada e sidecar alterado (`docs/adr/0012-preview-como-golden-com-sidecar.md:40-42`).

## 4. O que precisa ser DECIDIDO

| ID | Decisão | Opções | Recomendação (rascunho) | Dono | Gatilho | ADR |
|---|---|---|---|---|---|---|
| H1 | Publicar a quebra de `0.3.0` | (a) manter `Unreleased`; (b) publicar minor com notas e CI verde; (c) reverter a quebra para `0.2.x` | (b), sem reverter SRI/CORS; atualizar `README.md`, `CHANGELOG.md` e `llms*.txt` no mesmo diff | mantenedores de `html-auy` (`MODULE.md:5`) | contrato estável e gates verdes duas vezes | ADR 0013 já registra a quebra (`docs/adr/0013-sri-em-assets.md:30-31`); nova ADR só se a política de versão mudar |
| H2 | Origem do digest SRI | (a) constante `SRI_FROM_BUILD` versionada pelo consumidor; (b) gerador `auy gen` deriva `cdn.manifest.json` e entrega `Integrity` | (b) quando o gerador existir; enquanto isso, (a) com honestidade explícita e sem promessa de "nada escrito à mão" | dono do gerador `auy` + consumidor que publica o asset | `auy gen --check` passar a cobrir `cdn.manifest.json` e `integrity` | ADR 0013 (`22-24`, `38-43`); nova ADR se a origem do digest mudar |
| H3 | U2 / instalação PWA | (a) criar `<install>`/`Pwa::install()`; (b) manter bloqueado e registrar a recusa; (c) módulo JS hasheado no crate | (b), sem workaround; (a) e (c) exigem mudança das regras duras, não adaptação local | mantenedores de `html-auy` com dono do FRAMEWORK | nova decisão arquitetural que permita código executável sem violar `AGENTS.md:93-105`, mais evidência de consentimento | ADR 0016 (`13-22`); reabertura exige ADR nova |
| H4 | Prova de compatibilidade de `Partial`/`Swap` | (a) documentar só o modelo tipado; (b) e2e do adaptador com OOB/`<hx-partial>`, foco e `axe` pós-swap; (c) emitir `hx-*` no crate | (b) no consumidor; (a) continua válido como limite; (c) rejeitada (`AGENTS.md:98`) | dono do adaptador do consumidor | primeiro consumidor real de `Partial` ou divergência observada no e2e | nova ADR se a fronteira de transporte mudar; `docs/adr/0006-portas-tipadas-de-confiança.md:6-12` é a base |
| H5 | Publicar medição de agente | (a) razão com autorrelato; (b) protocolo com contador do provedor e verificador externo; (c) manter `skip` | (b); (c) é o estado honesto até existir medição; (a) é proibida (`MODULE.md:110`) | verificador externo + mantenedores | dataset congelado, `output_tokens` do provedor e julgamento externo disponíveis | ADR 0009 e 0010 (`docs/adr/README.md:84-85`) |
| H6 | Fechar evidência humana | (a) marcar gate como aprovado por inspeção interna; (b) amostragem com participantes reais e divergência ligada ao diff | (b); (a) é verde falso (`docs/design/29-semantica-e-gates.md:102-106`) | população afetada em cada produto | amostragem real com tecnologia assistiva | ADR 0010; nova ADR se a fronteira semanticamente mudar |
| H7 | Nomear as três costuras | (a) manter fronteiras implícitas em `AGENTS.md`; (b) declarar relógio/id, integração e SRI/pipeline com `swap|fake|failure`, dono e gatilho | (b), sem abrir I/O no crate | mantenedores de `html-auy` | primeiro gate ou contrato novo que cruze uma fronteira | nova ADR se uma costura virar porta pública |

## 5. Rascunho do que falta para ser membro pleno (contratos pendentes, não código)

- **`contract/release/0.3.0`:** versão, quebra intencional, manifesto de migração e arquivos derivados atualizados juntos. Não descreve implementação; apenas o que o consumidor pode esperar (`CHANGELOG.md:16-21`).
- **`contract/sri-pipeline`:** entrada (bytes do artefato), saída (`integrity` + `crossorigin`), dono da geração, forma de versionamento, modo de falha e `reproduce` quando o digest estiver desatualizado. Até `auy gen` existir, o contrato declara a constante versionada como pendente, não como garantia (`docs/adr/0013-sri-em-assets.md:22-24`).
- **`contract/partial-swap`:** semântica observável de `Partial`, `MainSwap`, `Swap` e ordem de atualizações; quem serializa, quem aplica e quem roda `axe` depois do swap (`docs/design/07-js-e-assets.md:170-182`). Não autoriza `hx-*` no crate.
- **`contract/u2-negativo`:** ausência de `<install>`, de `Pwa::install()` e de módulo JS, com condição explícita de reabertura (`docs/adr/0016-instalacao-pwa-bloqueada.md:15-22`). É contrato de exclusão, não promessa.
- **`contract/evidence-and-measure`:** quem mede, quem julga, o que é publicado e o que permanece `pending`; razão em tokens só com `output_tokens` do provedor (`docs/evidence/agent/README.md:7-19`).
- **`contract/agent-window`:** mapa das oito perguntas em no máximo cinco arquivos e orçamento de `ctx --brief`, sem duplicar `MODULE.md` (`../AIOA-thesis/AGENTS.md:15-24`, `174-186`).
- **`contract/seams/three`:** relógio/id (ausência no núcleo), integração (consumidor/navegador) e costura adicional (build/CDN), cada uma com `swap|fake|failure`, dono e gatilho observado (`../AIOA-thesis/AGENTS.md:70`).

Nenhum item acima é código. Cada um, quando sair do rascunho, entra em `MODULE.md` ou em `docs/design/`, com ADR no mesmo diff se mudar contrato, gate ou fronteira.

## 6. Prova (comandos do `AGENTS.md` e teste de remoção)

Comandos canônicos em `AGENTS.md:146-185`; o único sinal de pronto é `AGENTS.md:55-56`.

```bash
# superfície AIOA
./repo ctx module=html-auy --brief
./repo verify module=html-auy --strict
./repo gen --check
./repo index --check

# prova de domínio e instrumentação
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --locked
cargo test -p html-auy --features audit --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
python3 tools/gen_spec.py --check
python3 tools/validate_spec.py
python3 tools/check_preview.py --check
python3 tools/semantic_evidence.py validate
python3 tools/agent_measure.py validate
python3 -m unittest discover -s tools/tests
cargo +1.92 test --workspace --lib --locked
```

Interpretação honesta dos comandos: `agent_measure.py validate` termina com `measure.absent`/exit 3 e `evidence.semantic` fica `pending` sem amostragem (`repo:153-175`, `docs/evidence/agent/README.md:7`); esses `skip` não são falha nem aprovação. `./repo gen --check` hoje verifica tabela, preview e índice, não `cdn.manifest.json` (`repo:314-322`).

Teste de remoção: todo gate novo precisa de sinal observável, erro acionável, população beneficiada e medição antes de entrar em `verify` (`MODULE.md:99`, `docs/design/29-semantica-e-gates.md:108-111`). O golden já tem prova registrada com cópia modificada de HTML e sidecar (`docs/adr/0012-preview-como-golden-com-sidecar.md:40-42`). Para H2–H7, o teste de remoção ainda é pendente de execução: desligar o mecanismo em clone isolado e verificar que diff, erro ou custo mudam; se nada mudar, o gate sai (`../AIOA-thesis/AGENTS.md:37`).

## 7. Limites honestos

- **ADR 0013 e minor `0.3.0` pendente:** a mudança de API já está registrada e aceita, mas a versão não foi publicada; `README.md:9-10` ainda mostra `0.2` e `CHANGELOG.md:18-19` declara o minor pendente.
- **`cdn.manifest.json`/`integrity`:** a prova depende de `auy gen`; hoje o digest é constante de build versionada, e um valor desatualizado falha no navegador, não na compilação (`docs/adr/0013-sri-em-assets.md:22-24`, `../FRAMEWORK/docs/design/03-cdn-e-edge.md:84`, `../css-auy/decisions/AIOA-06.md:16`). Não há selo de SRI gerado neste crate.
- **U2:** bloqueado por ADR 0016, sem workaround; nenhum `<install>`, módulo JS ou tipo que prometa `beforeinstallprompt` (`docs/adr/0016-instalacao-pwa-bloqueada.md:15-22`). `delivery.pwa` continua bloqueado no FRAMEWORK.
- **`agent_measure.py validate`:** sem medições versionadas; a razão em tokens não é publicada e `agent.measure` é `skip` (`docs/evidence/agent/README.md:7`, `repo:165-174`).
- **`Partial`/`Swap`:** o crate entrega modelo tipado; não escolhe transporte, não emite `hx-*`, não renderiza e não prova swap real (`crates/html-auy/src/response.rs:1-7`, `docs/design/07-js-e-assets.md:170-182`). Compatibilidade de OOB/`<hx-partial>`, foco e `axe` pós-swap depende do adaptador e do e2e do consumidor.
- **Evidência humana:** `evidence.semantic` é `pending/manual` sem amostragem real; gate interno não prova leitor de tela, teclado alternativo, contraste composto ou uso por populações (`docs/design/29-semantica-e-gates.md:99-106`, `120-124`).
- **Orçamento de tempo:** `verify < 60 s` e duas execuções verdes são critério da tese (`../AIOA-thesis/AGENTS.md:174-187`), não resultado medido neste rascunho.
- **Camada paralela:** nenhum campo `a11y.*` ou `security.*` é proposto aqui; acessibilidade e segurança continuam sendo propriedades do contrato e do gate (`MODULE.md:109`, `docs/adr/0007-erro-estruturado-nas-ferramentas.md:38-43`).

## 8. Próximo comando e definição de pronto

Próximo comando: `./repo verify module=html-auy --strict`.

Definição de pronto para este plano: duas execuções consecutivas do comando acima com o mesmo golden e envelope acumulado, `./repo gen --check` sem divergência, janela de agente em até cinco arquivos e `ctx --brief` dentro de 12.288 bytes, `verify < 60 s` medido com instrumento/commit/população, cada gate tocado aprovado no teste de remoção, e H1–H7 decididos com ADR no mesmo diff (`../AIOA-thesis/AGENTS.md:172-193`). `skip` honesto em `agent.measure` e `evidence.semantic` é pendência nomeada: não transforma o módulo em membro pleno nem autoriza selo de universalidade, segurança real ou correção de domínio (`../AIOA-thesis/AGENTS.md:202`, `docs/design/29-semantica-e-gates.md:120-124`).
