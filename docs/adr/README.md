# ADRs — decisões técnicas

Um **ADR** (*Architecture Decision Record*) registra uma decisão que muda um contrato do projeto:
API pública, vocabulário, formato dos bytes, política de segurança, acessibilidade, versionamento ou
processo de engenharia. Uma decisão por arquivo; o arquivo nasce aceito ou proposto e não é reescrito
depois.

O registro histórico das decisões anteriores à adoção de ADRs continua em
[`../design/13-decisoes.md`](../design/13-decisoes.md). Ele é registro e contexto; uma decisão nova
não reescreve uma decisão antiga — ou a mantém, ou a supera com status explícito.

## Quando criar

Crie um ADR quando a mudança:

- altera a API pública, a semântica de um tipo ou o formato canônico de saída;
- muda a spec, uma invariante ou o escopo de uma regra (`block`/`type`/`output`);
- troca uma dependência, o toolchain, a MSRV ou o gate de CI;
- adiciona um escape hatch, uma exceção de CSP ou um caminho de confiança;
- muda a organização da documentação de forma que quebre links ou o processo de contribuição.

Não crie ADR para correção de bug, refactor interno sem mudança de contrato, formatação ou ajuste de
texto. Esses casos pertencem ao teste, ao commit e à documentação de uso.

## Formato mínimo

O template vigente está em [`TEMPLATE.md`](TEMPLATE.md): dez seções obrigatórias (`Gatilho`,
`Pedido`, `População afetada`, `Oráculo`, `Contraexemplo`, `Alternativa real`, `Escolha`,
`Consequência`, `Não provado`, `Gatilho de reavaliação`).

O arquivo `NNNN-slug.md` é imutável depois de aceito. Uma mudança de entendimento vira outro ADR com
`Status: superado por ADR-XXXX` no antigo.

## Exemplo mínimo da diferença

Exemplo didático (D36 e ADR 0002 não existem): o registro antigo é uma seção narrativa no ledger; o
ADR separa decisão, estado, consequências e alternativas em um arquivo próprio.

```diff
- ## D36 — Cache de página
- **Contexto.** A página pública é recalculada a cada request.
- **Decisão.** O adapter calcula `ETag` sobre os bytes finais.
- **Consequência.** `304` é possível; cache privado não reutiliza o público.
+ # ADR 0002 — Cache de página
+
+ - Status: proposto
+ - Data: 2026-11-09
+
+ ## Contexto
+ A página pública é recalculada a cada request.
+
+ ## Decisão
+ O adapter calcula `ETag` sobre os bytes finais.
+
+ ## Consequências
+ `304` é possível; cache privado não reutiliza o público.
+
+ ## Alternativas
+ `ETag` do modelo (rejeitado: diverge do HTML) e cache sem validação (rejeitado: serve conteúdo velho).
```

O ADR real e completo que inaugura esta pasta é o
[`0001-separar-design-de-adr.md`](0001-separar-design-de-adr.md).

## ADRs

| ADR | Decisão | Status |
|---|---|---|
| [0001](0001-separar-design-de-adr.md) | Separar `design/`, `usage/` e `adr/`; novos contratos viram ADR | aceito |
| [0002](0002-sem-exportacao-fora-do-rust.md) | Sem exportação fora do Rust: sem `html-vocab`, wasm, F7 ou portas | aceito |
| [0003](0003-manifesto-raiz-e-superficie-repo.md) | Manifesto raiz e superfície `repo` como único caminho de contexto, teste, verificação, geração e índice | aceito |
| [0004](0004-semanticnode-e-projecao-base.md) | `SemanticNode` com enums fechados e `semantic` como projeção-base exaustiva | aceito |
| [0005](0005-selar-sinks-de-escape.md) | Selar `Render` e `AttrValue`: escape por contexto sem bypass público | aceito |
| [0006](0006-portas-tipadas-de-confiança.md) | Portas tipadas de confiança; dado nunca é autoridade de efeito | aceito |
| [0007](0007-erro-estruturado-nas-ferramentas.md) | Envelope AIOA e erro estruturado em todas as ferramentas | aceito |
| [0008](0008-indice-derivado.md) | `index/1` derivado dos manifestos, com `manifestsHash` e escritor único | aceito |
| [0009](0009-instrumento-agent-measure.md) | Instrumento `agent-measure/1`: sinais componentes sem autorrelato | aceito |
| [0010](0010-evidence-semantic-honesto.md) | `evidence.semantic` honesto: `pending` ou `observed`, sem uso inventado | aceito |
| [0011](0011-excecao-ncsa-do-fuzz.md) | Exceção NCSA nomeada e versionada apenas para `libfuzzer-sys` no fuzz | aceito |
| [0012](0012-preview-como-golden-com-sidecar.md) | Preview como golden derivado com sidecar de oito chaves | aceito |
| [0013](0013-sri-em-assets.md) | SRI obrigatório e CORS tipado em assets externos; D34 superada neste ponto | aceito |
| [0014](0014-robots-e-formatos-tipados.md) | `RobotsDirective`/`Robots` e formatos de imagem/áudio tipados | aceito |
| [0015](0015-pwa-tipada.md) | PWA tipada: dois `theme-color`, apple-capable, ícones de manifesto e `/sw.js` fixo | aceito |
| [0016](0016-instalacao-pwa-bloqueada.md) | Sem `<install>` e sem módulo JS; `delivery.pwa` permanece bloqueado | aceito |
| [0017](0017-api-sem-allow-amplo.md) | Reestrutura de API exigida pelo clippy, sem `allow` amplo | aceito |
| [0018](0018-asset-policy-e-plano.md) | `AssetPolicy`/`AssetPlan` com type-state estrito, ordem canônica e metadados derivados | aceito |
| [0019](0019-terceiros-isolados.md) | Terceiros isolados: iframe estrito e `TrustedMarkup` de um único produtor registrado | aceito |
| [0020](0020-legado-inline-explicito.md) | Legado inline explícito com política, hash/nonce CSP e aviso estruturado | aceito |
| [0021](0021-listas-dinamicas.md) | Listas dinâmicas com `List` | aceito |
| [0022](0022-manifesto-unico-e-contrato-de-fronteira.md) | Manifesto único, adoção critical e Contratos de Fronteira derivados | aceito |
| [0023](0023-excecoes-de-lint-e-clippy.md) | Exceções locais de lint/clippy e ausência de telemetria runtime | aceito |
| [0024](0024-evidencia-de-exclusao-tri-estado.md) | Evidência de exclusão em `exclusion-evidence/1` com `not_verified` honesto | aceito |
| [0025](0025-cache-longo-com-hash-canonico.md) | Cache longo só com hash canônico do router | aceito |
| [0026](0026-superficie-publica-nao-exaustiva-e-erros.md) | Superfície pública não exaustiva e erro uniforme | aceito |
| [0027](0027-verificacao-com-gate-report-e-self-test.md) | `repo verify` real, `gate-report/1` e self-test adversarial | aceito |
| [0028](0028-llms-full-unico-e-excecao-de-tamanho.md) | `llms-full.txt` único e exceção pontual de tamanho | aceito |
| [0029](0029-liberacao-0.2.3-com-evidencia-pendente.md) | Liberação `0.2.3` com evidências `not_verified` e modo `--release` validado por ADR | aceito |
| [0030](0030-extensoes-de-shell-para-composicao.md) | Extensões explícitas de shell para composição tipada (`main_id`, `body_assets`, posse do `h1`) | aceito |
| [0031](0031-liberacao-0.2.4-com-evidencia-pendente.md) | Liberação `0.2.4` com evidências `not_verified` e composição de shell | aceito |
| [0032](0032-upload-e-midia-tipados.md) | Upload multipart fechado em `UploadMethod`, `MediaSource`, políticas de origem e `Mime` de vídeo/áudio | aceito |
| [0033](0033-liberacao-0.3.0-com-evidencia-pendente.md) | Liberação `0.3.0` com evidências pendentes | aceito |
| [0034](0034-liberacao-0.4.0-com-autenticacao-e-evidencia-pendente.md) | Liberação `0.4.0` com autenticação de campo, `status_id`, spec `2.3.0` e evidências pendentes | aceito |

## Registro histórico (D0–D35)

Estas decisões foram tomadas antes da pasta `adr/` e permanecem no ledger original, com o texto
completo em [`../design/13-decisoes.md`](../design/13-decisoes.md).

| ID | Decisão | Estado |
|---|---|---|
| D0 | Não publicar como crate | superada por D35 |
| D1 | Contexto de escape é o tipo | aceita |
| D2 | Não existe `Raw`/`PreEscaped` público | aceita |
| D3 | `style=` é escape hatch; `on*` não existe | aceita |
| D4 | Sem escape hatch para atributo | aceita |
| D5 | A spec é dado versionado | aceita; emenda D27 |
| D6 | Um parser, três passes | aceita; emenda D28 |
| D7 | O macro é a API da página; as funções são o contrato | aceita |
| D8 | Validação local no macro, global no lint | aceita |
| D9 | Zero `unsafe`, dependências mínimas, sem `syn` | aceita |
| D10 | Acessibilidade: tipo primeiro, advisory com ratchet | aceita; emenda D28 |
| D11 | `Page` é o único construtor de resposta HTML | aceita |
| D12 | Tema é dado; CSS é derivado e servido como arquivo | aceita |
| D13 | JavaScript só como asset declarado | aceita |
| D14 | Byte é contrato: determinismo obrigatório | aceita |
| D15 | Congelamento por minor; quebra é major | aceita; emenda D28 |
| D16 | Esquema 2 da spec: `required` só de atributo, elemento multi-categoria | aceita |
| D17 | O corpus `_RUST/*` é referência, não dogma | aceita |
| D18 | `hx-*` não entra no vocabulário (o conceito entra) | aceita |
| D19 | Atributo booleano é presença, e o tipo é `bool` | aceita |
| D20 | Sem custom elements | aceita |
| D21 | Toda invariante declara escopo: `block`, `type` ou `output` | aceita |
| D22 | Elementos de documento só existem no `Page`; `html!` os recusa | aceita |
| D23 | `<form>` só existe via `Form::open`, que exige o token CSRF | aceita |
| D24 | Contribuições para o shell são valor devolvido (`View`), nunca pilha ambiente | aceita |
| D25 | `Field` + `FieldState` derivam todo `aria-*` de campo | aceita |
| D26 | `Class` é combinável; attribute bag não existe; `data-*` fecha por gate | aceita |
| D27 | A tabela de elementos: TOML normativo, gerador uma vez, paridade testada | aceita |
| D28 | Não existe binário de tarefas | aceita |
| D29 | Tema e shell de consumidor ficam fora do crate | aceita |
| D30 | `N4` é módulo atrás de feature, não crate nem binário | aceita |
| D31 | `Msg` é trait do consumidor; o crate não conhece locale | aceita |
| D32 | Toolchain: pin `1.100.1`, MSRV `1.92` | aceita |
| D33 | Flexibilidade de HTML válido não é escape hatch | aceita |
| D34 | Assets, root e `style` controláveis sem quebrar o contrato | aceita |
| D35 | Publicar `0.1.0` como crate público | aceita |

## Onde a decisão aparece

Uma decisão aceita precisa deixar rastro:

- no código, via tipo, invariante, teste ou `trybuild`;
- em `design/`, na página que explica o contrato;
- em `usage/`, quando muda o uso do consumidor;
- no `CHANGELOG.md`, quando muda o comportamento público.

O ADR registra a decisão e as alternativas; ele não substitui o teste nem a documentação de uso.
