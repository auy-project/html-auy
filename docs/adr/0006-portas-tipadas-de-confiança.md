# ADR 0006 — Portas tipadas de confiança

- Status: aceito
- Data: 2026-12-11

## Contexto

O crate gera HTML para aplicações que também leem banco, resolvem idioma, autenticam pessoas e
enviam mensagens. A tentação é transformar esses dados em autoridade: aceitar URL livre, destino
nomeado pelo chamador, `shell` aberto, credencial do modelo ou estado de acesso representado só
por cor e cadeado. A tese AIOA fixa a frase normativa: contrato nomeia a operação, adaptador
valida, sistema de destino autoriza por requisição. Sem portas tipadas, essa frase viraria texto
de segurança, não fronteira no código.

## Decisão

1. O crate público não faz I/O, não lê ambiente, não usa relógio, aleatoriedade ou `HashMap`, não
   escolhe locale nem conhece HTTP. `Prompt`, documento recuperado e descritor são dados; nenhum
   deles seleciona verbo, destino ou permissão.
2. A confiança é expressa por tipo e por porta fechada: `LUrl`, `ExternalUrl`, `Href`, `Src`,
   `SrcSet`, `CsrfToken`, `Form::open`, `Action`, `Method`, `Lang`, `FieldName` e `Page`. O
   chamador fornece valor validado; o crate emite markup, nunca efeito.
3. `SemanticNode.value` é dado até mesmo quando descreve erro, expiração ou recuperação. Os
   estados `locked`, `expiring`, `expired`, `recovery-available` e `logged-out` são
   `SemanticStatus` no mesmo evento da superfície — não categoria separada, cor ou ícone isolado.
4. Não existe registro de funções aberto, `shell`, URL livre, caminho livre ou credencial nomeada
   pelo chamador. Não há campo `security.*`, projeção `security` nem gate de terceiro pilar.
   Operações consequentes, quando existirem no consumidor, exigem `dry-run`, diff nomeado e
   confirmação no adaptador; a autorização permanece no sistema de destino.
5. A fronteira de cada porta relevante está em `invariants[]` do manifesto (`trust.boundary`,
   `escape.single_context`, `markup.no_raw_string`), com comando de prova e teste colocalizado.

## Consequências

- Uma decisão de confiança aparece no diff como tipo, invariante ou erro estruturado, não em
  relatório posterior. Fronteira de linguagem, efeito e proveniência passa a ter dono nomeado.
- O consumidor precisa resolver preferências e autorizar efeitos no composition root; o crate
  entrega bytes determinísticos e não promete segurança de infraestrutura nem conformidade.
- Gates que fiscalizam a fronteira: `surface.exports`, `boundary.imports`,
  `determinism.injected`, `errors.structured` e `secrets.absent`. `repo verify module=html-auy
  --strict` é o comando de prova.
- Custo: valores precisam ser construídos pelos tipos, e operações do consumidor precisam de
  validação explícita no adaptador. Ganho: texto hostil não muda comportamento do gerador.
-Esta ADR não afirma resistência a ataque real; teste adversarial e revisão de permissões
  continuam necessários.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Aceitar `&str` em URL, nome e estado de acesso | a validação migra para o adaptador, onde não aparece no contrato nem no diff |
| Terceiro pilar "segurança" com projeção própria | cria duas verdades e um campo que o gerador não lê |
| Permitir `shell`/URL livre para "flexibilidade" | transforma texto em autoridade e amplia a superfície de efeito sem dono |
| Confiar em revisão de cada efeito consequente | não é arquitetura: depende de vigilância e falha sob carga |

## Gatilho

Mudança de contrato, superfície, gate ou fronteira registrada nesta decisão.

## Pedido

Eliminar a divergência descrita em Contexto sem reabrir o contrato público.

## População afetada

Consumidores da API pública, mantenedores do módulo e gates de CI; populações de usuários são alcançadas apenas pelos artefatos gerados.

## Oráculo

`derived`: os testes e gates do repositório que acompanham a decisão.

## Contraexemplo

A situação de Contexto sem esta decisão: o comportamento antigo deve falhar no teste ou gate citado na decisão.

## Alternativa real

Manter o comportamento anterior e registrar a divergência no design (rejeitada por deixar duas verdades).

## Escolha

A decisão registrada nas seções Decisão/Escolha/Formato deste arquivo.

## Consequência

As consequências descritas neste arquivo; `./repo verify module=html-auy --strict` fiscaliza o contrato.

## Não provado

Uso real por população, contraste, foco, layout e navegador real não são provados por este ADR nem por testes unitários.

## Gatilho de reavaliação

2027-06-30 ou quando um teste/gate que sustenta a decisão mudar.
