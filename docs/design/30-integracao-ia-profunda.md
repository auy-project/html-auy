# html-auy — integração profunda com IA

**Status: contrato.** Documento de design verificado por `./repo verify module=html-auy --strict`; o que depende de navegador real permanece `manual pendente`.


> **Estado:** parcialmente implementado em 2026-12-16. O crate já tem `ToolId`,
> `ToolDescription`, `ToolParamDescription`, `Form::tool`/`ToolForm`, `JsonForScript`,
> `AgentLiveRegion` e os nós semânticos de mensagem, citação, cartão, confirmação, erro e orçamento,
> todos com teste colocalizado. Protocolo `WebMCP`, origem exposta, CSS de movimento reduzido e
> amostragem humana continuam fora deste crate.
> **Norma:** [`../../MODULE.md`](../../MODULE.md) e `../../../AIOA-thesis/tese/`; em divergência, o
> `MODULE.md` prevalece.
> **Documento de conjunto:** `../../../FRAMEWORK/docs/design/07-integracao-ia-profunda.md` (checkout do `FRAMEWORK` fora deste repositório).

## 1. O que este crate possui neste elo

O vocabulário HTML tipado, o escape por contexto, `SemanticNode` como projeção-base, `ProjectionKind`,
`TrustedMarkup` com produtor único, `ExternalFrame`, `Form`/`Field`, `AssetPlan`/`AssetPolicy` e
`JsonForScript`. Em IA, este crate responde a uma pergunta só:

> **Como uma saída de modelo vira interface sem virar markup confiável?**

A resposta: vira **texto** ou **dado tipado**, nunca `Markup` cru. Renderizar markdown do modelo exige
um renderizador registrado que produza `TrustedMarkup`; sem ele, o texto é escapado como texto.

Invariantes do manifesto usadas aqui: `markup.no_raw_string`, `escape.single_context`,
`vocabulary.generated`, `id.audit_compatible`, `asset.plan.strict`, `third_party.single_producer`,
`field.error_announced`, `track.srclang` ([`../../MODULE.md:19-40`](../../MODULE.md)).

## 2. WebMCP: atributos tipados, não string livre

WebMCP expõe ferramentas da página ao agente do navegador por atributos no formulário. O crate possui
a emissão; o protocolo é do adaptador.

Proposta de forma:

```text
Form::tool(ToolId, ToolDescription)          // ToolId derivado de operation.id, validado
Field::tool_param(ToolParamDescription)      // derivado do label/description do campo
```

Regras:

- `ToolId` é newtype validado, derivado do registro de operações; não existe `&str` livre.
- `toolparamdescription` não repete rótulo acessível; descreve o parâmetro em linguagem de domínio.
- Atributo desconhecido ou fora do registro falha na construção, nunca é ignorado.
- A origem permitida (`exposedTo`/`fromOrigins`) vem do manifesto no adaptador; não é atributo
  escolhido pelo chamador.
- A ferramenta exposta é a mesma operação da UI: mesmo input, mesma política, mesma prova.

## 3. Semântica da interface de agente

Toda peça da conversa é `SemanticNode` antes de ser pixel:

| Peça | `nature` | Regra |
|---|---|---|
| mensagem do agente | `text` | `lang` obrigatório; texto escapado |
| mensagem do usuário | `text` | `lang`; sem eco de segredo |
| citação | `link` | `source_ref` legível; não abre payload sem autorização |
| cartão de ferramenta | `group` + `status` | estados de domínio, não enum paralelo |
| confirmação pendente | `action` + `status` | efeito nomeado; prazo quando houver |
| erro do agente | `status` | erro no nó do `aria-describedby` |
| custo/orçamento | `quantity`/`money` | valor exato, sem float cru |

Estados de agente não inventam um enum novo: usam `nature`/`status` existentes ou são estados de
domínio declarados no contrato. `SemanticNode.status` continua fechado.

## 4. Streaming acessível

Streaming de texto é região viva, mas com disciplina:

- `aria-live="polite"` e `aria-atomic="false"` na região que recebe conteúdo **estável**;
- não anunciar cada token: anunciar por frase, por bloco concluído ou por evento de estado;
- no máximo uma região viva polida por tela; erro vai para a mesma região, não para uma segunda;
- foco nunca muda sozinho durante o stream;
- `prefers-reduced-motion` desliga animação de digitação;
- o estado (`pensando`, `aguardando confirmação`, `concluído`) é texto, não só cor ou spinner.

## 5. Conteúdo de terceiros e modelo

- Markdown do modelo: renderizador registrado → `TrustedMarkup`; sem renderizador, texto escapado.
- Widget de terceiro (chat de provedor, visualização de documento): `ExternalFrame` com sandbox
  mínimo, `referrerpolicy` e CSP própria; nunca participa de `SemanticNode` público nem de SRI.
- Configuração do cliente AG-UI: `JsonForScript` com serialização segura; nunca `<script>` inline
  montado por string.
- Saída de modelo nunca alimenta nome de atributo, tag, id ou classe.

## 6. Ameaças e provas

| Ameaça | Mecanismo | Prova proposta |
|---|---|---|
| XSS por saída de modelo | texto escapado; sem `Raw` | `trybuild` de modelo tentando `Markup` |
| Atributo injetado | vocabulário gerado; `ToolId` validado | atributo desconhecido não compila |
| Widget de terceiro escapa | `ExternalFrame` + CSP | golden de sandbox mínimo |
| Stream inacessível | região viva única, anúncio estável | teste de anúncio por frase |
| Erro só por cor | texto + `status` | golden de estado com `lang` |
| Parâmetro sem nome acessível | `Field` + `toolparamdescription` | árvore semântica do formulário |

## 7. Gates

`semantic.contract`, `semantic.exhaustive` e `evidence.semantic` continuam condicionais à superfície
de produto. Nenhum gate `webmcp.*` é criado: o sinal é coberto pela validação do vocabulário e pelo
teste da operação. Amostragem com NVDA, VoiceOver, TalkBack, Braille, teclado alternativo e ampliador
continua obrigatória quando a fronteira muda.

## 8. Limites honestos

- O crate emite markup; não implementa o protocolo WebMCP nem decide origem.
- `SemanticNode` completo não prova uso real por pessoas com deficiência.
- Renderizador registrado de markdown é superfície de ataque: sanitização e allowlist são do
  consumidor, com dono e ADR.
- Streaming acessível é heuristicamente melhor, não universalmente correto; teste com pessoas.

## 9. Próximo comando

```bash
repo ctx module=html-auy
repo test module=html-auy
repo verify module=html-auy --strict
```

## 10. Revisão de implementação

Implementado neste crate:

- `ToolId` derivado de id canônico de operação, `ToolDescription` e `ToolParamDescription` não
  vazios; `Form::tool` emite `toolname`/`tooldescription` e `FieldState::tool_param` emite
  `toolparamdescription` no controle.
- `AgentLiveRegion` com uma região `role=status`, `aria-live=polite`, `aria-atomic=false` e
  `AgentAnnouncement` sem variante de token; erro usa a mesma instância.
- `message`, `citation`, `tool_card`, `confirmation`, `error` e `budget` projetam nos enums já
  fechados de `SemanticNature`/`SemanticStatus`.
- `JsonForScript` serializa, valida e escapa JSON para `<script type="application/json">`.

Ainda não implementado aqui: atributos de origem (`exposedTo`/`fromOrigins`) são do
adaptador/manifesto; animação por `prefers-reduced-motion` é CSS do consumidor; a prova com
`trybuild` de saída de modelo em posição de markup, a árvore semântica de formulário e a
amostragem com pessoas continuam pendentes.
