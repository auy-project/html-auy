# Evidência de medição do agente

Este diretório implementa o protocolo de [21 — Medição do agente](../../../AIOA-thesis/tese/21-medicao-do-agente.md) aplicado a `html-auy`.

`dataset.jsonl` é o conjunto **fixo** de tarefas. Cada linha tem `schema: agent-dataset/1`, `task_id`, `family`, `prompt`, decisões corretas com critério executável, `baseline`, `image_digest`, `runtime` e `expected_files`. As tarefas são congeladas antes da execução: não se cria tarefa depois de ver resultado, não se descarta tarefa que falhou e nenhuma linha contém solução.

**Não há medições versionadas aqui.** `python3 tools/agent_measure.py validate` termina com `measure.absent` (exit `3`) e `repo verify` reporta `agent.measure` como `skip`. Isso é intencional: a tese não publica tokens por decisão correta sem contagem do provedor.

Para executar o protocolo:

1. Fixe `git_sha`, imagem e runtime; preencha `baseline` no dataset quando a execução começar.
2. Entregue `./repo ctx module=html-auy --brief` sem histórico e registre `ctx_bytes`.
3. Execute a tarefa com log de leitura e voltas; colete `files_opened` e `turns`.
4. Rode `./repo verify module=html-auy --strict` duas vezes seguidas; registre `verification_latency_ms` e o hash do relatório em `repo_verify`.
5. O verificador **externo ao agente** julga `correct_decisions` pelo critério nomeado no dataset.
6. Grave cada execução como um arquivo `*.json` com `schema: agent-measure/1` neste diretório; repetições viram arquivos distintos com o mesmo `task_id`.
7. Agregue com `python3 tools/agent_measure.py aggregate`; publique mediana e variância. Com `output_tokens: null`, publique apenas `ctx_bytes` — nunca uma razão em tokens.

Nenhum campo de autorrelato entra: "sentir que ficou mais fácil" não é medição. O agente avaliado não atribui nota a si mesmo.
