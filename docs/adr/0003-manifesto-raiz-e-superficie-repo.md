# ADR 0003 — Manifesto raiz e superfície `repo`

- Status: aceito
- Data: 2026-12-11

## Contexto

Antes desta decisão o repositório tinha documentação de arquitetura, uso e duas ADRs, mas nenhum
manifesto legível por máquina na raiz nem um único comando que respondesse, com o mesmo envelope,
pelo contexto, pelo teste, pela verificação, pela geração e pelo índice. Um agente em contexto
limpo precisava inferir dono, token, contrato público e comando de prova de textos diferentes. A
tese AIOA exige uma unidade de contexto, trabalho, verificação e propriedade com **um dono, um
token, uma fronteira**; sem isso, a decisão é refeita em cada sessão.

## Decisão

1. `MODULE.md` na raiz é o manifesto do produto `html-auy`: `id`, `token`, `name`, `owner`,
   `summary`, `public.contracts`, `data`, `commands`, `read_first` e `invariants`, seguidos de
   `## Como mudar` e `## Não fazer`. `owner: st-all-one` é declaração do repositório, derivada da
   URL de origem; não afirma autoria individual de linhas.
2. `./repo` é a superfície única: `ctx`, `test`, `verify`, `gen --check`, `index --check`. Com
   `--json`, `stdout` contém somente o envelope
   `{"success":…,"command":…,"data":…,"error":…,"warnings":…}`; diagnósticos vão para `stderr`.
3. `repo ctx module=html-auy` termina sempre com `repo verify module=html-auy --strict`. O pacote
   é orçado; estourar o orçamento é erro com `reproduce`, não corte silencioso.
4. `repo verify module=html-auy --strict` é o único sinal de pronto. Falha alto em `--strict`,
   acumula gates em ordem fixa e devolve `code`, `message`, `reproduce` e `hint` no erro.
5. `repo gen --check` e `repo index --check` comparam derivados com a fonte; nenhum derivado é
   editado à mão. Os manifestos de crate complementam o manifesto raiz sem criar outro módulo de
   produto nem outro token de despacho.

## Consequências

- A pergunta "quem decide, qual é o contrato, como provo?" tem uma resposta por arquivo e um
  comando verificável; `MODULE.md` entra em `repo ctx`, e os comandos nele precisam resolver.
- O envelope é a forma estável de integração; mudar chave ou exit é quebra de contrato com ADR.
- Custo assumido: dois arquivos de superfície (`MODULE.md` e `repo`) precisam permanecer em
  paridade com os gates e com a documentação; `manifest.valid`, `commands.live` e
  `verify.only_gate` fiscalizam essa paridade.
- O estado de pronto deixa de ser "o teste que eu rodei passou" e passa a ser o relatório de
  `verify` com todos os gates; verde isolado é informação, não entrega.
- Não há afirmação de uso real por populações nesta decisão: ela organiza descoberta e prova.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Manter só a wiki de uso e o `README.md` como fonte do contrato | prosa não é legível por máquina e o agente refaz a busca em cada sessão |
| Criar um comando por verificação sem envelope comum | cada erro teria um formato e um `reproduce` diferente, aumentando voltas após a falha |
| Aceitar `verify` verde fora da superfície | dois sinais de pronto permitem escolher o mais barato, não o correto |
| Gerar `MODULE.md` a partir do `Cargo.toml` | o manifesto carrega invariantes e limites que o índice do ecossistema não exprime |
| Registrar cada crate como módulo de produto com token próprio | criaria três donos de contrato para uma única API pública; os manifestos de crate são fatias, não produtos |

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
