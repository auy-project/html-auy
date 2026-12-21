# ADR 0011 — Exceção NCSA do fuzz

- Status: aceito
- Data: 2026-12-11

## Contexto

A política de supply chain do workspace permite apenas licenças permissivas e proíbe fontes
desconhecidas. O job de fuzz roda em workspace próprio, com `libfuzzer-sys = "0.4"`, e o
`deny.toml` desse workspace precisa autorizar a licença **NCSA** para essa dependência. A exceção
é facilmente confundida com afrouxamento global: se migrar para a allowlist principal, toda
dependência futura com NCSA passaria sem decisão.

## Decisão

1. A allowlist global de `deny.toml` permanece a mesma do projeto pai: `MIT`, `Apache-2.0`,
   `Apache-2.0 WITH LLVM-exception`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, licenças Unicode,
   `Zlib`, `BSL-1.0` e `CC0-1.0`. NCSA **não** entra nessa lista.
2. Existe exatamente uma exceção nomeada: `[[licenses.exceptions]] allow = ["NCSA"]` para
   `name = "libfuzzer-sys"`, `version = "0.4.13"`, no `deny.toml` do workspace de fuzz.
3. A exceção cobre somente o caminho de fuzz (`fuzz/`), que não é publicado, não é dependência
   normal de `html-auy` e não entra no binário do consumidor. O alvo `parser` alimenta
   `expand` com tokens arbitrários e serve para provar que o compilador não sofre ICE de biblioteca.
4. Qualquer segunda dependência NCSA, upgrade de `libfuzzer-sys` para versão fora da exceção ou
   tentativa de usar a licença no workspace principal exige ADR nova ligada ao diff, com dono e
   alternativa testável. `cargo deny check` no workspace e `cd fuzz && cargo deny check` no
   CI são os comandos de prova.

## Consequências

- O default permanece seguro: afrouxar a allowlist exigiria decisão explícita, e a exceção
   nomeada não se propaga por conveniência.
- Custo: upgrades de `libfuzzer-sys` podem exigir atualização da exceção; isso é intencional e
   aparece no diff como mudança de política, não como silently allow.
- Verificação: `cargo deny check` e `cd fuzz && cargo deny check` no CI; `cargo tree -p html-auy
  -e normal` continua sem dependência NCSA. O job `fuzz` roda
  `cargo fuzz run parser -- -max_total_time=30`.
- A exceção não é afirmação de auditoria de licença nem de que o código de terceiro é seguro;
   ela registra o limite exato do que foi permitido.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Colocar NCSA na allowlist global | permite toda dependência futura NCSA sem decisão e afrouxa o default do produto |
| Remover o job de fuzz para evitar a exceção | troca um risco nomeado por perda do teste que impede pânico do parser |
| Substituir `libfuzzer-sys` por gerador próprio | mais código de harness e nenhuma garantia de cobertura equivalente; não resolve a licença de outra forma |
| Exceção sem versão fixada | upgrade automático ampliaria o escopo da autorização sem diff visível |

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
