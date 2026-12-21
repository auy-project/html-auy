# ADR 0004 — `SemanticNode` e projeção-base `semantic`

- Status: aceito
- Data: 2026-12-11

## Contexto

A API de `html-auy` já emitia HTML tipado, mas a semântica necessária a outros meios — nome
legível, natureza, valor, idioma, estado e alternativa de mídia — ainda podia ser decidida no
adaptador da aplicação. Nesse modelo, `aria-label` e rótulos de CLI são remendos que envelhecem:
muda o valor e o nome fica obsoleto; muda o idioma e a vocalização fica errada; muda o estado e
ele continua representado só por cor. A tese AIOA chama isso de semântica decidida tarde.

## Decisão

1. `crates/html-auy/src/semantic.rs` publica `SemanticNode`, construído apenas por
   `SemanticNode::try_new`. São obrigatórios `id`, `name`, `nature`, `value` e `lang`; `status` e
   `alternative` viajam no mesmo nó. `SemanticNature` tem o enum fechado `text`, `money`, `date`,
   `time`, `duration`, `percentage`, `identifier`, `quantity`, `boolean`, `enum`, `status`,
   `action`, `link`, `media`, `group`; `amount` não é valor válido. `SemanticStatus` tem o enum
   fechado `idle`, `saving`, `saved`, `disabled`, `error`, `locked`, `expiring`, `expired`,
   `recovery-available`, `logged-out`.
2. `SemanticNature::Media` exige pelo menos uma `SemanticAlternative` com `media`, `kind`, `text`
   e `lang`. Falta de campo, valor fora do enum ou mídia sem alternativa devolve
   `SemanticError` com `code: "semantic.contract"`.
3. `ProjectionKind` registra oito saídas em ordem canônica: `semantic`, `json`, `summary`, `trace`,
   `visual`, `voice`, `cli`, `telemetry`. `semantic` é a base; as demais derivam do mesmo nó em
   `SemanticNode::project` por `match` exaustivo. `kind` externo desconhecido falha
   `semantic.exhaustive`; novo `ProjectionKind` sem braço no projetor não compila.
4. `telemetry` é `scalar|null` derivado da contagem estrutural de alternativas; nenhum texto do
   nó entra nessa saída. Redação acontece em `try_new`, antes da primeira projeção, e nenhuma
   projeção lê fonte externa.
5. `SemanticNode.value` é dado: nunca verbo, destino, credencial ou autorização. Não existe
   projeção `a11y`, campo `a11y.*`, modo acessível paralelo nem `security.*`.

## Consequências

- O mesmo `id` e o mesmo estado atravessam AST, contrato, teste, CLI e rótulo; a saída visual e a
  saída por voz derivam da mesma árvore, sem duas verdades.
- O custo é a construção explícita do nó e a disciplina de registrar projetor para cada novo
  `kind`. A exaustividade é checada pelo compilador, não por convenção.
- `repo test module=html-auy --test semantic` cobre os erros estruturados; o contrato é descrito
  em [`../design/29-semantica-e-gates.md`](../design/29-semantica-e-gates.md).
- Estado de erro, expiração, bloqueio e recuperação tem forma no nó, mas nenhum gate aqui prova
  que uma pessoa consegue operar o produto com tecnologia assistiva; essa verificação continua
  humana e está separada em ADR própria.
- Domínio complexo e estado de AST não são forçados para dentro dos enums: vivem em contrato de
  domínio e na trilha selada.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| `aria-label` calculado no adaptador | fica desatualizado quando valor, idioma ou estado mudam; decisão invisível no diff do gerador |
| Projeção `a11y` ao lado das outras | cria "versão normal" e "versão acessível" divergentes, com dois caminhos de manutenção |
| `nature` aberto como string | cada projetor precisaria aceitar valores imprevistos; `semantic.exhaustive` perderia sinal |
| Gerar telemetria a partir de `name`/`value` | vazaria texto do nó para uma saída não PII; a regra de redaction seria tarde demais |
| Reutilizar `SemanticStatus` para estado de domínio | `issued`/`cancelled` não são estado observável de interface e corromperiam o enum fechado |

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
