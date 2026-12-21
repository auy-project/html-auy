# 29 — Semântica, confiança e gates

**Status: contrato.** Documento de design verificado por `./repo verify module=html-auy --strict`; o que depende de navegador real permanece `manual pendente`.


Este documento descreve o contrato novo de `html-auy` depois da segunda passada AIOA. Ele
explica **por que** a semântica nasce no tipo e **onde** cada fronteira aparece no diff. Não é
checklist de acessibilidade: nenhuma contagem de `aria-*` nem gate interno prova uso real por
populações. O uso permanece em [`../usage/README.md`](../usage/README.md); as decisões estão em
[`../adr/README.md`](../adr/README.md).

## 1. Uma verdade, oito saídas

`SemanticNode` é a unidade de significado da interface. Ele é construído por
`SemanticNode::try_new(SemanticNodeInput)`: `id`, `name`, `nature`, `value` e `lang` são obrigatórios
e entram em `SemanticNodeInput::new`; `status` e `alternative` chegam pelos builders do mesmo input
e viajam no nó ([`ADR 0017`](../adr/0017-api-sem-allow-amplo.md)). `SemanticNature` e
`SemanticStatus` são enums fechados, com as listas normativas em
[`../adr/0004-semanticnode-e-projecao-base.md`](../adr/0004-semanticnode-e-projecao-base.md).
Mídia sem alternativa não passa. `value` é dado — nunca verbo, destino ou permissão.

O nó é selado na construção. Um único `match` em `SemanticNode::project` deriva as projeções:

```text
SemanticNode (selado em try_new)
   ├── semantic   base obrigatória: id, name, nature, value, lang, status?, alternative?
   ├── json       contrato de dados estável
   ├── summary    resumo determinístico para ctx e operador
   ├── trace      evidência reidratável
   ├── visual     superfície visual
   ├── voice      superfície por voz
   ├── cli        superfície de operador, legível sem cor e sem terminal moderno
   └── telemetry  scalar|null, sem PII
```

`ProjectionKind::ALL` fixa a ordem canônica. Acrescentar variante sem braço no projetor é erro de
compilação; `project_named` com `kind` desconhecido devolve `SemanticError` com
`code: "semantic.exhaustive"`. Isso é exaustividade de contrato, não lista de capacidades
declaradas. `telemetry` deriva da contagem estrutural de alternativas e não contém nome, valor ou
texto de alternativa; redação acontece antes da primeira projeção, dentro de `try_new`.

O que muda na prática: quando o valor monetário muda de idioma, o nome, o `lang` e a projeção por
voz mudam juntos no mesmo nó; quando um estado de acesso muda, `locked`, `expiring`, `expired`,
`recovery-available` ou `logged-out` viaja com a superfície — não como borda vermelha, cadeado ou
posição. A correção acontece no contrato e no gerador, nunca num `aria-label` aplicado depois.
A pergunta "quem fica de fora por esta decisão, nesta camada, para esta população?" continua sendo
feita antes da edição e respondida no próprio diff.

## 2. Escape e sinks

O escape tem três funções e três contextos em `crate::escape`: texto, valor de atributo e corpo de
JSON-LD. O contexto está no tipo escolhido na construção (`Text`, `AttrVal`, `Href`, `Src`,
`SrcSet`, `Alt`, `JsonLd`, `Timestamp`). `Markup` não nasce de `String`, `&str` ou `Display`; não
existe `Raw`, `PreEscaped` ou `|safe`.

`Render` e `AttrValue` são traits selados por `sealed::Sealed`: o consumidor usa, mas não
implementa. Um `impl Render` externo poderia escrever HTML cru no buffer e recriar o bypass que
os tipos proíbem; o selo remove essa porta em vez de alertar contra ela. `style=` continua como
escape hatch auditado. `data-*` é contrato entre markup e JS do consumidor, fiscalizado por
`spec/data.toml` e `tools/data_check.py`, não abertura para HTML arbitrário.

## 3. Confiança como condição dos dois pilares

Não existe terceiro pilar, campo `security.*` nem projeção `security`. Confiança é a condição que
impede o caminho mais barato de se tornar inseguro:

| Fronteira | Regra no contrato | Onde aparece |
|---|---|---|
| Linguagem | Prompt, documento recuperado, descritor e mensagem de agente par são dados; só operação declarada define verbo | conjuntos fechados de comandos e projeções; operação desconhecida falha com `unmatched.operation` |
| Efeito | Contrato nomeia, adaptador valida, destino autoriza por requisição; efeito consequente exige `dry-run` e confirmação | `invariants[]` do manifesto e ADR ligada ao diff; o crate não executa efeito |
| Proveniência | Artefato gerado tem marcador e escritor único; `manifestsHash` prova freshness, não assinatura | `index.json`, sidecars, `gen.only_path` e `index.fresh` |

O crate não faz I/O, não lê ambiente, não resolve locale e não conhece HTTP. Preferências de
idioma, meio, movimento e escala são dados resolvidos no composition root; o ônus da adaptação é
do sistema, não da pessoa. Nenhuma renúncia a meio considerado padrão é silenciosa: exige ADR com
população afetada e alternativa descartada.

## 4. Superfície e instrumentos

`MODULE.md` na raiz declara dono, token, contrato público, comandos e invariantes. `./repo` é a
única superfície: `ctx`, `test`, `verify`, `gen --check`, `index --check`. Com `--json`, `stdout`
contém só o envelope AIOA e `stderr` contém diagnóstico. Erro é objeto com `code`, `message`,
`reproduce`, `hint` e `retryable`; exits canônicos são `0`, `1`, `2`, `3`, `4` e `8`.

`index.json` é derivado de todos os `MODULE.md` por `tools/gen_index.py`; `manifestsHash` compara
bytes canônicos. `agent-measure/1` registra `ctx_bytes`, `output_tokens`, `files_opened`, `turns`,
`correct_decisions`, `verification_latency_ms`, `git_sha`, `image_digest` e `runtime`, sem
autorrelato. `output_tokens: null` impede publicação da razão em tokens; `correct_decisions: 0`
é inválido para a razão. O julgamento é externo ao agente, e a agregação usa mediana e variância.
Há um único `MODULE.md` na raiz, sob o dono declarado pelo repositório; manifestos de crate não existem (ADR 0022).

## 5. Gates como sinal, não como selo

`repo verify module=html-auy --strict` é o único sinal de pronto. Os gates de base rodam em ordem
fixa e acumulam falhas com `id`, `status`, `file`, `line`, `hint` e `ms`. Os gates condicionais de
produto entram quando há superfície e saem pelo teste de remoção:

| Gate | Sinal observável | O que não prova |
|---|---|---|
| `semantic.contract` | Nó sem campo obrigatório, enum fora do conjunto, mídia sem alternativa | Que a pessoa entende ou consegue operar a superfície |
| `semantic.exhaustive` | `kind` sem projetor; saída que reconstrói regra em vez de derivar do nó | Que as saídas são úteis em voz, CLI ou ampliação |
| `evidence.semantic` | Registro `exclusion-evidence/1` sem amostragem real: `status: not_verified`, população, nível E, baseline, facilitador e consentimento opaco | Uso real por populações; `not_verified` bloqueia `--strict` e nenhum participante é inventado para fechar gate |
| `secrets.absent` | Valor com forma de credencial, PII, caminho absoluto ou timestamp em golden/`ctx` | Resistência a ataque real |

`evidence.semantic` usa `exclusion-evidence/1`; `pass`/`fail` exigem amostragem real E1–E4 com
identidade nomeada, e `not_verified` é reportado como `not_verified` e bloqueia `--strict` — verde
falso é pior que pendência declarada. `agent.measure` sem medições versionadas também fica
`not_verified`, nunca `pass`. Quando a
amostragem com NVDA, VoiceOver, TalkBack, Braille, teclado alternativo ou ampliador encontra
divergência, o achado volta a `SemanticNode`, `operations`, gerador e golden na mesma mudança. Um
relatório separado não é entrega.

Gates de produto não são checklist: cada um precisa de sinal que muda quando a regra é violada,
erro acionável com próximo comando, população beneficiada, teste de remoção e medição de linha de
base. Se desligar o gate não muda diff, erro, custo ou uso, ele sai. Ao mesmo tempo, remover um
meio de uso não é "otimização": é exceção com dono, população e ADR ligada ao diff.

## 6. Golden, preview e limites

Os HTML do portal em [`../../examples/portal_governamental_preview/README.md`](../../examples/portal_governamental_preview/README.md)
são golden derivados do exemplo, com sidecar de oito chaves. `check_preview.py --check` compara
bytes e valida o sidecar; `--write` é o único caminho de regeneração. Golden prova derivação e
determinismo, não uso por pessoas.

O que continua fora do alcance deste repositório: regra de domínio correta, ataque real,
conformidade regulatória, infraestrutura e implantação, medição composta de contraste no browser e
uso real por populações. A tese remove adaptação imposta por mau design; não remove tecnologia
assistiva nem participação de pessoas. Encerrar é declarar o que foi verificado e o que permanece
pendente com dono e próximo comando.

## Decisões relacionadas

[0003 — Manifesto raiz e superfície `repo`](../adr/0003-manifesto-raiz-e-superficie-repo.md) ·
[0004 — `SemanticNode` e projeção-base](../adr/0004-semanticnode-e-projecao-base.md) ·
[0005 — Selar sinks de escape](../adr/0005-selar-sinks-de-escape.md) ·
[0006 — Portas tipadas de confiança](../adr/0006-portas-tipadas-de-confiança.md) ·
[0007 — Erro estruturado](../adr/0007-erro-estruturado-nas-ferramentas.md) ·
[0008 — Índice derivado](../adr/0008-indice-derivado.md) ·
[0009 — `agent-measure/1`](../adr/0009-instrumento-agent-measure.md) ·
[0010 — `evidence.semantic` honesto](../adr/0010-evidence-semantic-honesto.md) ·
[0012 — Preview como golden](../adr/0012-preview-como-golden-com-sidecar.md)
