# ADR 0018 — `AssetPolicy` e `AssetPlan`: política tipada, plano estrito e emissão canônica

- Status: aceito
- Data: 2026-12-15

## Gatilho

`template-auy` (F2/F5) precisa declarar assets de terceiros com SRI, CORS, prioridade, mídia e
ordem sem passar a ter tipos próprios de link/script. Hoje `Asset`/`Assets` guardam apenas a ordem de
declaração e não há caminho para dizer "este script externo é obrigatório com SRI e vem por último"
sem espalhar `bool` e ordenação ad-hoc na template. Comando que mede a fronteira:
`./repo verify module=html-auy --strict`; sequência de implementação `11-sequencia-implementacao.md`
§4.1 (P1a), do módulo `template-auy`.

## População afetada

- Consumidores de `html-auy` que montam o `<head>` e precisam de ordem repetível entre páginas.
- Autores da `template-auy`, que projetam política na AST e não reimplementam validação nem escape.
- Operadores de cache/CDN, que dependem de nome com hash para `immutable` e de SRI para terceiros.
- Quem fica de fora nesta camada: o crate não escolhe CDN, não gera hash, não lê sessão e não
  autoriza emissão; o consumidor continua dono do pipeline de build, do CSP e do deploy.

## Alternativa real

1. **Política como `struct` com `bool`s e ordem numérica aberta** (`require_sri: bool`, `u8`):
   menos tipos, mas aceita `255`, combinações inválidas e `strict()` continuaria disponível;
   rejeitada porque move para runtime o que o compilador pode recusar.
2. **`HashMap<AssetKey, Entry>`**: `O(1)` médio, mas a ordem de iteração não é contrato, quebra
   byte-idêntico entre execuções e é explicitamente proibido pelo gate `determinism.injected`.
   Rejeitada por medição: duas execuções com o mesmo conjunto devem dar a mesma ordem.
3. **Tipo único `AssetPlan` sem type-state, com `strict()` validando em runtime**: possível, mas
   um plano com política poderia chamar `strict()` e parecer estrito; rejeitada porque o teste
   negativo de `trybuild` (`tests/ui/asset_plan_strict_rejects_policy.rs`) só existe se o estado
   estiver no tipo.

## Escolha

- `AssetKey<'static>` valida chave dot-separated (segmentos `[a-z][a-z0-9_-]*`, até 8 segmentos e
  64 bytes); `AssetOrder` é `First | Normal | Last` com `Ord` derivado pela declaração.
- `AssetPolicy<'static>` tem campos fechados e lê por acessores: `name`, `owner`, `mode`,
  `sri_mode`, `crossorigin_mode`, `fetch_priority`, `media_mode`, `asset_order`. `new` cria modo
  `Policy`, `dynamic` cria `Dynamic`; ambas começam com SRI/CORS `Required`, prioridade ausente,
  mídia herdada e ordem `Normal`. Os builders mantêm os nomes do contrato: `sri`, `crossorigin`,
  `priority`, `media`, `order`.
- `AssetPlan<StrictPlan>` é o padrão; `insert_policy` transita para `AssetPlan<OpenPlan>` (onde
  `insert_dynamic` também existe). `strict()` só é definido no estado estrito; se um `merge`
  trouxer política para um plano tipado como estrito, `strict()` devolve o erro estruturado
  `asset.plan.not_strict`. `resolve()` existe nos dois estados e devolve só `Assets` na ordem
  `(ordem, chave)` — política/dynamic não viram markup nem tipo paralelo.
- `Vec` + comparação total + `sort_by` estável; dedupe por chave (chave repetida com asset diferente
  é erro `asset.plan.duplicate_key`; com o mesmo asset é idempotente) e depois por igualdade de
  `Asset` (mantém a chave canônica). Nenhum `HashMap`, I/O, relógio, aleatoriedade, sessão, nonce,
  `unsafe`, `unwrap`/`expect`/`panic` no crate.
- `SriMode::Required` falha com `asset.plan.sri_required` se `asset.integrity()` é `None`;
  `CrossOriginMode::Required` falha com `asset.plan.crossorigin_required` se
  `asset.crossorigin()` é `None`. Todo erro tem `code`, `message`, `reproduce` fixo
  (`repo verify module=html-auy --strict`), `hint` e `retryable: false`, sem valor do chamador.

### Convenção derivada de `immutable` e `same_origin`

`same_origin = valid_path(asset.href())`: a mesma validação de caminho interno já usada por
`Asset::style`, sem novo parser. `immutable` é **derivado pelo resolvedor**, nunca um `bool`
declarado: é `true` quando, em um asset da própria origem, algum segmento do path contém um token
isolado de 6 a 64 dígitos hex minúsculos (`app.a1b2c3.css`, `/assets/deadbeef/app.css`). O token
precisa estar separado por `.`, `-` ou `_` do resto do nome; maiúsculas, tokens mais curtos e URLs
externas não contam. O hash no nome é o do conteúdo, gerado no build do consumidor; o digest de SRI
é outra coisa e continua vindo de `Integrity`.

### As três perguntas

1. **Custo** — o plano troca uma lista de `Asset` por chave + política; o custo é um módulo e
   testes nomeados, e o benefício medido é ordem idêntica entre duas inserções diferentes e duas
   execuções (`tests/asset_plan.rs::canonical_order_is_independent_of_insertion_order`,
   `::merge_is_deterministic_for_the_same_set`). Se a ordem mudasse, `ETag` mudaria sem mudança de
   conteúdo.
2. **Exclusão** — quem não tem política não ganha acesso a `strict()` em plano aberto, e nenhuma
   template ganha tipo paralelo de asset: a AST projeta `AssetKey`/`AssetPolicy` e o crate emite.
   Consumidor sem build com hash continua com `immutable = false`: não há atalho declarativo.
3. **Autoridade** — política é dado validado, não autorização: nome e dono são auditoria; quem
   autoriza a emissão é o chamador ao montar o plano e o adaptador ao servir o documento. Se este
   texto virar instrução, ele só pode pedir `resolve()`/`strict()` com os tipos fechados — não pode
   escrever arquivo, abrir URL, escolher origem nem gerar nonce.

## Consequência

- Novos contratos públicos em `html-auy`: `AssetKey`, `AssetOrder`, `SriMode`, `CrossOriginMode`,
  `MediaMode`, `AssetMode`, `AssetPolicy`, `AssetPlan`, `AssetPlanError`, `ResolvedAssets`,
  `ResolvedAsset`, `StrictPlan`, `OpenPlan`. `Asset`/`Assets` não mudam de forma.
- A ordem de emissão deixa de ser a ordem de inserção quando há `order` ou chaves fora de ordem;
   consumidores que dependiam da ordem de escrita devem declarar `AssetOrder` explicitamente.
- `strict()` em plano com política é erro de compilação; o runtime só cobre o caso de `merge` que
  traz política para um plano tipado como estrito.
- Verificação: `cargo test -p html-auy --all-features --locked`, `cargo clippy -p html-auy
  --all-targets --all-features -- -D warnings`, `TRYBUILD=overwrite cargo test -p html-auy --test
  ui` (geração do `.stderr`) e `./repo verify module=html-auy --strict` duas vezes.

## Gatilho de reavaliação

Reabrir quando F5 precisar de uma espécie de política fora dos cinco campos fechados, quando
`template-auy` começar a duplicar validação de asset, quando dois planos com o mesmo conjunto
produtor de bytes divergirem em duas execuções, ou quando um asset externo precisar ser marcado
`immutable` sem hash de conteúdo no path.
