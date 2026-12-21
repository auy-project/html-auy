# ADR 0013 — SRI obrigatório em assets externos

- Status: aceito
- Data: 2026-12-11

## Contexto

`Asset::external_style`, `external_script` e `external_classic_script` aceitavam só a URL. Isso
permitia CDN sem verificação de integridade e contradizia a regra de que o crate não publica
fronteira de confiança implícita. D34 ("assets, root e `style` controláveis") não previa SRI; a
revisão AIOA a considera superada neste ponto. `Integrity::parse` também aceitava padding canônico
em qualquer posição, enfraquecendo a validação.

## Decisão

1. Os construtores `external_*` passam a exigir `Integrity<'static>` e `CrossOrigin`, nessa ordem:
   `Asset::external_* (href, integrity, crossorigin)`. O shell emite `integrity` e `crossorigin` em
   `<link>`/`<script>`, inclusive em asset da própria origem via `Asset::with_integrity`.
2. `Integrity::parse` aceita apenas `sha256`/`sha384`/`sha512`,-base64 canônico e padding no fim:
   a checagem usa `padding != expected.1 || digest.trim_end_matches('=').contains('=')`, sem
   fatiamento (o crate nega `indexing_slicing`).
3. Até existir `auy gen`, o digest é uma constante `SRI_FROM_BUILD` gerada no build do consumidor e
   **versionada junto com o artefato**. Um digest desatualizado falha no navegador em runtime; o
   compilador não o valida. Nenhuma promessa de "nada escrito à mão" vale nesse interim.
4. `CrossOrigin::UseCredentials` só é seguro com origem explícita e
   `Access-Control-Allow-Credentials: true`; com `Access-Control-Allow-Origin: *` o navegador
   rejeita a resposta credencialada e o SRI nunca é verificado. A wiki registra a ressalva; os
   construtores continuam aceitando os dois modos porque `use-credentials` é legítimo em CDN
   privada.
5. O minor `0.3.0` fica **pendente até o release**; esta mudança não bumps versão sem decisão do
   mantenedor.

## Consequências

- Migração: todo `Asset::external_style("…")` vira
  `Asset::external_style("…", sri, CrossOrigin::Anonymous)`; o mesmo vale para os dois construtores
  de script. A quebra é intencional: ausência de SRI não pode passar despercebida.
- Custo: o consumidor precisa publicar o digest gerado no build e atualizá-lo com o artefato. Isso
  é responsabilidade de build, não do crate.
- Verificação: `tests/page.rs::external_assets_carry_mandatory_sri_and_cors`,
  `tests/values.rs::integrity_validates_sri_metadata` e `python3 tools/validate_spec.py`;
  `cargo clippy -- -D warnings` cobre a ausência de indexação.
- Nenhuma afirmação de segurança além de SRI: CSP, CORS e cache continuam gates do consumidor.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Manter `external_*` com um argumento e recomendar SRI na wiki | camada advisory; a revisão exige erro ou tipo, não conselho |
| Calcular o digest em runtime no crate | I/O e relógio são proibidos; o crate é `no_std` |
| Aceitar `integrity` como `&str` livre | reabre o sink e permite algoritmo fraco |
| Restringir os construtores a `Anonymous` | `use-credentials` é válido em origem privada; a ressalva documentada preserva o caso legítimo |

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
