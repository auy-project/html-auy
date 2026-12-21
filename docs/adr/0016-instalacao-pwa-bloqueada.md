# ADR 0016 — Instalação PWA não entra no crate

- Status: aceito
- Data: 2026-12-11

## Contexto

U2 do `FRAMEWORK/docs/design/02-limitacoes-upstream.md` pedia `<install>` com fallback e uma chamada
a `navigator.install()` em módulo hasheado do próprio crate. As regras duras de `html-auy` proíbem
`<script>` inline, `on*`, handler gerado e dependência normal; nenhum tipo do crate pode prometer
`beforeinstallprompt`, um evento do navegador que depende de estado externo e de consentimento.

## Decisão

1. Não há elemento `install`, projeção `Pwa::install()` nem módulo JavaScript neste crate.
2. Nenhum tipo público promete `beforeinstallprompt`, disponibilidade de instalação nem ativação.
   O consumidor decide se e quando ouve o evento, em código próprio, e usa os metadados de
   [`ADR 0015`](0015-pwa-tipada.md) para tornar o app instalável.
3. `delivery.pwa` permanece `bloqueado` no FRAMEWORK até que exista uma decisão arquitetural que
   permita código executável sem violar as regras duras — o que exigiria uma ADR nova e mudança do
   contrato, não um workaround.
4. Esta ADR registra o conflito; não cria stub, espaço reservado nem camada advisory.

## Consequências

- Nenhum script é emitido pelo crate; CSP sem nonce continua possível.
- O gate de instalação com consentimento do navegador não é aprovado por esta mudança.
- Verificação: `python3 tools/validate_spec.py` (sem `install`), `./repo verify module=html-auy
  --strict` e revisão do FRAMEWORK, onde o gate segue bloqueado.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| `<install>` com atributos de evento | quebra a regra 6 e reintroduz handler gerado |
| Módulo JS hasheado gerado pelo crate | exige build próprio, redefine fronteira e não pode provar o evento |
| Tipo `InstallPrompt` que "promete" o evento | promessa falsa: o navegador pode não dispará-lo |
| Camada advisory documentando o consentimento | regra 12 proíbe advisory no lugar de erro/gate |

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
