# ADR 0009 — Instrumento `agent-measure/1`

- Status: aceito
- Data: 2026-12-11

## Contexto

A tese define **tokens por decisão correta** como métrica-modelo, mas nenhuma medição existente no
repositório a calcula. `medicoes.jsonl` mede custo de teste, verificação e golden por linguagem;
publicar a razão a partir dessas linhas seria falsificar a métrica: não há tokens, decisões,
voltas nem arquivos abertos nelas. Sem instrumento com protocolo explícito, o número vira
estimativa, melhor de várias execuções ou impressão do próprio agente.

## Decisão

1. Cada execução registrada pelo instrumento `agent_measure` grava uma linha JSONL com schema
   `agent-measure/1`: `schema`, `task_id`, `language`, `git_sha`, `image_digest`, `runtime`,
   `ctx_bytes`, `output_tokens`, `files_opened`, `turns`, `correct_decisions`,
   `verification_latency_ms`, `status`, `repo_verify`, `notes`.
2. `output_tokens` vem do contador do provedor e é `null` quando ausente; nesse caso a razão não é
   publicada em tokens — apenas o sinal `ctx_bytes` é reportado. `ctx_bytes / 4` é aproximação
   declarada, não medição de tokenizador.
3. `correct_decisions` é julgado por verificador externo ao agente, com asserções nomeadas e
   `repo verify`. `correct_decisions: 0` é resultado inválido para a razão, não divisão por zero.
   `repo_verify` guarda o hash do relatório; `status` é observado, não autorrelatado.
4. Repetições produzem linhas distintas com o mesmo `task_id`. Agregação publica mediana e
   variância, nunca só o melhor resultado. Dataset é congelado antes da execução; nenhuma tarefa
   é criada depois de ver o resultado nem descartada depois de falhar.
5. A linha não contém e-mail, ator, credencial, caminho absoluto, timestamp gerado ou UUID.
   `python3 tools/agent_measure.py validate` checa o schema; `repo ctx module=html-auy --brief`
   é o pacote entregue antes da primeira edição.
6. Nenhum número de razão é publicado até o protocolo ser executado no mesmo `git_sha` e imagem.
   O relatório distingue explicitamente "sinal componente medido" de "razão completa medida".

## Consequências

- Há um formato estável para comparar configurações sem transformar opinião em número. Proveniência
  (`git_sha`, `image_digest`, `runtime`) viaja com a linha.
- Custo: o protocolo exige contador de tokens, logs de leitura e verificador externo. Sem isso,
  a publicação fica limitada aos sinais componentes — decisão honesta, não pendência escondida.
- Verificação do instrumento: `python3 tools/agent_measure.py validate` com linha válida e com
  `correct_decisions: 0`, `output_tokens: null` e campo desconhecido; cada caso devolve erro com
  `code`, `reproduce` e `hint`.
- A razão mede o agente; não mede valor do produto para quem o usa. Menos `ctx_bytes` pode
  aumentar `turns` e reduzir `correct_decisions`, então nenhum dos sinais é meta isolada.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Calcular a razão a partir de `medicoes.jsonl` | não há tokens nem decisões no arquivo; publicar seria falsificação |
| `ctx_bytes / 4` como contagem de tokens | aproximação declarada não é contagem de tokenizador |
| Autorrelato de dificuldade do agente | não é observável nem reproduzível e entra em conflito com verificador externo |
| Publicar o melhor de várias execuções | esconde variância e incentiva flake |
| Medir só tamanho do prompt | pacote curto ambíguo aumenta voltas e pode reduzir decisões corretas |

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
