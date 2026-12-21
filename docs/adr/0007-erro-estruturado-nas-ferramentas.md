# ADR 0007 — Erro estruturado nas ferramentas

- Status: aceito
- Data: 2026-12-11

## Contexto

Cada ferramenta do repositório poderia ter seu próprio formato de falha. Na prática isso significa
que, depois de um erro, o agente volta a varrer arquivos para descobrir o que aconteceu e qual é o
próximo comando. Erro de texto livre também é ambíguo para quem lê em outro idioma ou com leitor
de tela: "falhou" não diz o que tentar, e mensagem que repete um valor sensível transforma a falha
em vazamento.

## Decisão

1. Com `--json`, toda ferramenta (`repo`, `tools/validate_spec.py`, `tools/gen_spec.py`,
   `tools/check_links.py`, `tools/data_check.py`, `tools/gen_index.py` e as ferramentas de
   instrumento) emite somente o envelope AIOA em `stdout`:
   `{"success":true,"command":"…","data":{},"error":null,"warnings":[]}`. `stderr` contém apenas
   diagnóstico; nunca dado.
2. Erro é objeto fechado com `code`, `message`, `reproduce`, `hint`, `retryable`. `reproduce` é um
   comando executável; `hint` é a próxima ação, sem repetir o valor recebido. `retryable` é
   `false` para entrada inválida: nova tentativa cega não muda o resultado.
3. `tools/aioa_io.py` é a implementação compartilhada de envelope, erro estruturado e exits.
   Exits canônicos: `0` sucesso · `1` gate de conteúdo · `2` inválido · `3` não encontrado ·
   `4` conflito · `8` schema. Um gate de conteúdo que encontra problema usa `1` para preservar o
   contrato pré-existente dos comandos de spec, links e evidência.
4. Operação desconhecida falha alto com `unmatched.operation` e a lista de operações válidas;
   nenhuma entrada cai em ação padrão. `repo verify` reporta cada gate com `id`, `status`, `file`,
   `line`, `hint` e `ms`, acumulando falhas em ordem fixa.
5. Valor sensível não entra em mensagem, dica, golden ou `ctx`. Onde há golden, `secrets.absent`
   completa o conjunto e a dica nunca repete o valor detectado.

## Consequências

- A volta pós-erro vira execução de `reproduce`, não nova exploração. Leitor, operador e agente
  recebem a mesma informação estruturada.
- Mudança de chave do envelope, de exit ou de código de erro é mudança de contrato público: exige
  ADR nova e atualização dos consumidores do envelope.
- Verificação: `./repo bogus --json` deve terminar com exit `2` e erro `unmatched.operation`;
  `errors.structured` em `repo verify`; testes de `tools/aioa_io.py` e dos comandos que o usam.
- Erro estruturado não prova que a causa-raiz foi corrigida; ele reduz o custo de encontrá-la e
  não substitui teste de remoção nem julgamento de domínio.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Texto livre em `stderr` | não é analisável e obriga cada agente a interpretar a mensagem de um jeito |
| Envelope só em `stdout`, erro fora do `--json` | quebra a promessa de que `stdout --json 2>/dev/null` é sempre dado válido |
| Repetir o valor inválido na dica | vaza segredo em log e golden; o erro ensina sem ecoar a entrada |
| Exit único para toda falha | operador não distingue entrada inválida de conflito de derivado ou schema quebrado |
| Ação padrão para operação desconhecida | executa efeito não declarado e esconde decisão não tomada |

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
