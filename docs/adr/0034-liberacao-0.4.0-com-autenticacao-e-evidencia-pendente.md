# ADR 0034 — Liberação 0.4.0 com autenticação de campo e evidência pendente

- Status: aceito
- Data: 2026-12-22
- Versão: 0.4.0
- Dono: st-all-one
- Validade: 2026-12-31 ou até o próximo release, o que vier primeiro

## Gatilho

A integração com `auth-auy` precisa de campos de autenticação tipados (`inputmode`,
`enterkeyhint`, `spellcheck`, `autocapitalize`, `autocorrect`, `autofocus`) e de uma região viva
endereçável sem duplicar `id="status"`. A spec sobe para `2.3.0` com esses atributos globais
opcionais e a invariante de saída `autofocus_unique` (72 invariantes: 59 `block`, 4 `type`,
9 `output`), sem quebrar marcação antes válida. A `0.4.0` é publicada com os gates
`evidence.semantic` (amostragem com leitor de tela não realizada) e `agent.measure` (sem medições
versionadas com `output_tokens` do provedor) ainda em `not_verified`; o modo `--strict --release`
continua exigindo esta ADR.

## Pedido

Fechar a superfície de autenticação de `Field` sem strings livres, impedir reenvio de valor de
senha no HTML, tornar a região viva endereçável por `ShellData::status_id` e manter a política
honesta de evidência durante a publicação da `0.4.0`.

## População afetada

Consumidores de `html-auy 0.4.0` e dos crates AUY que montam formulários de login, OTP e passkey
(`auth-auy`, `template-auy`) e shells que dependem do id da região viva; mantenedores do CI/release
e pessoas que usam leitor de tela em formulários. Nenhuma pessoa foi recrutada para amostragem
nesta liberação.

## Oráculo

`requester/st-all-one`. `python3 tools/validate_spec.py` e `python3 tools/gen_spec.py --check`
conferem a spec `2.3.0`; os testes com foco em
`crates/html-auy/tests/forms.rs`, `tests/golden.rs`, `tests/page.rs` e `tests/audit.rs` cobrem os
bytes canônicos, o id da região viva, `password` sem `value` e `autofocus_unique`. O comando de
liberação é `./repo verify module=html-auy --strict --release` e
`python3 tools/check_release_decision.py --json`.

## Contraexemplo

`Field::input(..., InputType::Password, ...)` emite `value="segredo"`; o documento aceita dois
elementos com `autofocus`; `id="status"` duplicado não pode ser movido pelo shell; `inputmode` ou
`autocapitalize` caminham como `String` livre sem validação; ou o release passa com `fail > 0` ou
com `not_verified` sem ADR de liberação aceita para `0.4.0`.

## Alternativa real

1. Manter `FieldState` apenas com `autocomplete` e deixar o consumidor emitir os demais atributos à
   mão: rejeitada; reabre valores livres e torna o fluxo de OTP/passkey dependente de string solta.
2. Adicionar `id="status"` fixo sem `ShellData::status_id`: rejeitada; dois shells na mesma página
   ou um consumidor que já usa `status` colidiriam sem saída tipada.
3. Fazer o `audit` transformar múltiplos `autofocus` em aviso: rejeitada; o projeto não mantém
   camada advisory e o documento final precisa de uma única decisão de foco inicial.
4. Promover `evidence.semantic`/`agent.measure` a `pass`: rejeitada; fabrica evidência.

## Escolha

- `FieldState` ganha builders const com enums fechados (`InputMode`, `EnterKeyHint`,
  `Autocapitalize`, `Autocorrect`) e `spellcheck(bool)`/`autofocus(bool)`; `inputmode` e
  `enterkeyhint` só são emitidos em `<input>` de texto; em grupo de escolha, `autofocus` vai para
  a primeira opção habilitada.
- `Field::input` com `InputType::Password` nunca emite `value`; `Autocomplete` cobre os fluxos de
  senha e passkey.
- `html!` valida `autocapitalize`, `autocorrect` e `autofocus` (presença); `audit::check` ganha
  `autofocus_unique` e passa a 14 regras/9 invariantes de saída.
- `Page` emite `id="status"` por padrão e `ShellData::status_id(Id)` move o id.
- O release `--strict --release` aceita apenas `not_verified` declarado nesta ADR, sem alterar o
  bloqueio de `--strict` isolado.

## Consequência

Formulários de login, OTP e passkey têm uma superfície tipada e determinística; a senha não volta
ao HTML; o foco inicial é único no documento; o shell pode endereçar a região viva sem colisão.
O custo é uma mudança de bytes canônicos (id na região viva) documentada em `CHANGELOG.md`, o bump
minor `0.4.0`/spec `2.3.0` e a manutenção da decisão humana para as duas pendências de evidência.

## Riscos residuais

- Sem amostragem real com leitor de tela; o anúncio de status e a navegação de campos de OTP não
  foram validados com pessoas.
- Sem `output_tokens` do provedor; não há razão publicável de tokens por decisão correta.
- A regra `autofocus_unique` é estrutural e não prova que o foco inicial é o campo correto para o
  fluxo; o consumidor ainda escolhe qual campo recebe `autofocus`.
- A decisão vale só para `0.4.0` até `2026-12-31` ou o próximo release.

## Não provado

Não há observação real de leitor de tela, participante nomeado, consentimento ou medição de agente
com julgamento externo. O release não certifica acessibilidade universal, segurança de conteúdo
arbitrário nem desempenho sob carga.

## Gatilho de reavaliação

Antes de `0.4.1`, em `2026-12-31`, ao obter amostragem real ou ao mudar o catálogo MAIA de gates.
