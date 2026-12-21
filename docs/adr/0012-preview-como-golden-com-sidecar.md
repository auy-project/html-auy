# ADR 0012 — Preview como golden com sidecar

- Status: aceito
- Data: 2026-12-11

## Contexto

O portal governamental de exemplo gera quatro HTML (pt-BR, en, es, fr) que também servem para
visualização. Enquanto eram tratados como "apenas preview", podiam ser editados à mão para ajustar
aparência ou texto, sem que a mudança voltasse ao exemplo que os produz. O resultado é uma
documentação que parece correta mas não corresponde ao artefato do crate. Ao mesmo tempo, colocar
metadado de geração dentro do HTML poluiria o golden e o `ctx`.

## Decisão

1. Os quatro HTML em `examples/portal_governamental_preview/` são golden derivados de
   `cargo run -q -p html-auy --example portal_governamental` (com o locale como argumento, exceto
   pt-BR). Não são editados à mão.
2. Cada par tem sidecar `.meta.json` com exatamente oito chaves, nesta ordem: `format`,
   `generator`, `module`, `verb`, `contract_schema`, `input_fingerprint`, `marker`,
   `golden_sha256`. `input_fingerprint` é `sha256:` mais o hash canônico de
   `html-auy|portal_governamental|<locale>`; `golden_sha256` é o hash do `.json`/HTML correspondente,
   sem o sidecar.
3. `tools/check_preview.py --check` regenera em memória, compara bytes e valida o sidecar;
   `--write` é o único caminho de regeneração. Falhas usam erro estruturado com códigos
   `preview.generate`, `preview.missing`, `preview.stale`, `preview.sidecar_missing`,
   `preview.sidecar_invalid`, `preview.sidecar_schema` e `preview.sidecar_stale`.
4. `repo gen --check` e `gen.only_path` cobrem o par; edição manual de golden ou sidecar falha por
   divergência de bytes. O sidecar não entra em `ctx`, não é verdade e não é impresso como golden.
5. `assets/portal.css` é CSS do consumidor usado apenas nesta preview; contraste, alvo, foco e
   movimento medidos no browser continuam fora do que o golden prova.

## Consequências

- A preview passa a ser reproduzível: o mesmo exemplo e o mesmo locale produzem os mesmos bytes,
   e a divergência é detectada antes de virar documentação enganosa.
- Custo: mudar o exemplo exige `--write` e revisão dos quatro pares e sidecars. Isso é intencional —
   a mudança de contrato precisa aparecer no diff.
- Verificação: `python3 tools/check_preview.py --check --json`,
   `./repo gen --check`, e teste de remoção com cópia modificada de um HTML e de seu sidecar.
- Nenhuma afirmação de uso real por populações decorre da preview: ela é artefato de exemplo,
   não evidência de amostragem com tecnologia assistiva.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Manter HTML de preview editável à mão | duas fontes de verdade; o exemplo deixa de descrever o artefato gerado |
| Colocar `_generated` dentro do golden | polui o payload versionado e muda os bytes comparados pelo consumidor |
| Gerar sidecar fora do repositório | perde a prova de que o par foi escrito junto e comparado por bytes |
| Comparar apenas o HTML, sem sidecar | edição manual do sidecar passaria despercebida e `input_fingerprint` perderia efeito |
| Usar o HTML da preview como evidência de acessibilidade | golden prova derivação, não uso por pessoas nem medição de browser |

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
