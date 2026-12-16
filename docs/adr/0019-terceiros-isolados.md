# ADR 0019 — Terceiros isolados: iframe estrito e um único produtor de markup confiável

- Status: aceito
- Data: 2026-12-15

## Gatilho

`template-auy` (F5) precisa absorver conteúdo de terceiros sem transformar o crate em sanitizador
nem criar um segundo caminho de markup cru. Hoje `html-auy` tem `iframe` no vocabulário da macro,
mas não tem uma porta tipada que torne o sandbox mínimo o padrão, nem um tipo opaco de markup
confiável com produtor auditável. Sem isso, cada consumidor inventaria o próprio `Raw`/`|safe` e a
allowlist de terceiros ficaria fora de qualquer contrato. Comando que mede a fronteira:
`./repo verify module=html-auy --strict`; sequência de implementação `11-sequencia-implementacao.md`
§4.2 (P1b), do módulo `template-auy`.

## População afetada

- Consumidores que embutem widget, mapa, player ou formulário de terceiro e precisam de um iframe
  com `title`, `sandbox`, `referrerpolicy` e altura reservada sem montar atributos à mão.
- Consumidores que recebem HTML de editor ou provedor e precisam de uma única porta de markup
  confiável, com dono e versão de allowlist declarados.
- Autores da `template-auy`, que projetam `ExternalFrame`, `ExternalHtml` e `TrustedMarkup` na AST
  sem reimplementar escape, sandbox ou validação.
- Quem fica de fora nesta camada: o crate não busca o terceiro, não sanitiza HTML, não executa
  JavaScript, não escolhe origem, CSP, cookie ou cache e não autoriza efeito algum. O renderer é
  código do consumidor.

## Alternativa real

1. **Deixar o consumidor montar `<iframe>` com a macro e uma string de sandbox**: menos tipos, mas
   `sandbox` volta a ser string livre, `allow-scripts` + `allow-same-origin` passa, e nada obriga
   `referrerpolicy` nem altura. Rejeitada porque o defeito que importa (frame permissivo por
   omissão) ficaria no consumidor.
2. **Sanitizar HTML dentro do crate** (`ammonia`/DOM): daria um `Markup` “seguro”, mas traz parser de
   HTML hostil, dependência normal e uma decisão de ameaça para dentro do núcleo `no_std`, além de
   prometer segurança que nenhum sanitizador prova. Rejeitada por fronteira e por honestidade.
3. **Dois tipos confiáveis** (`SanitizedHtml` e `TrustedMarkup`): manteria a coexistência que a
   decisão D19 da `template-auy` corrige; dois sinks, um deles fora do gate. Rejeitada.
4. **`TrustedMarkup` como `From<String>`/`From<Markup>`**: conveniente, mas qualquer `Markup` do
   consumidor viraria confiável sem política nem dono. Rejeitada porque o tipo deixaria de afirmar
   qualquer coisa.

## Escolha

- `ExternalFrame` é a porta padrão: `new(ExternalUrl<'static>, Text<'static>, HeightPx)` valida
  título não vazio e emite `<iframe>` com `src`, `title`, `height` obrigatórios, `sandbox` sempre
  presente (vazio por padrão), `referrerpolicy="no-referrer"` sempre, e `width`/`loading`
  opcionais. Não há `srcdoc`, `allow`, `name`, `allowfullscreen` livre nem `on*` na superfície. A
  ordem de atributos é `src`, `title`, `width`, `height`, `sandbox`, `loading`, `referrerpolicy`.
- `SandboxToken` é enum fechado com os doze tokens da especificação; `Sandbox` guarda `Vec` na
  ordem canônica de declaração, deduplica e recusa `allow-scripts` com `allow-same-origin` em
  qualquer ordem de inserção. O conjunto vazio é o default e o mais restritivo.
- `ExternalHtml<'a>` é o dado de entrada do renderer: só `new(&str)` e `as_str()`, sem `Render`.
- `RenderPolicy<'a>` tem os quatro campos fechados `name`, `owner`, `allowlist_version` e
  `revalidate_when`, validados como 1–64 bytes de `[a-z0-9._-]` começando por letra minúscula ou
  dígito. Nome e dono são auditoria, não autorização.
- `RenderRegistry<'a>` é a única porta que produz `TrustedMarkup`: `register` associa política e
  `fn(ExternalHtml<'_>) -> Result<Markup, ThirdPartyError>`, recusando nome duplicado; `render`
  busca linearmente na ordem de registro (sem `HashMap`) e propaga o erro do renderer.
- `TrustedMarkup` é `pub struct TrustedMarkup(Markup)` com campo privado. Não existe
  `From<String>`, `From<&str>`, `From<Markup>`, `Raw`, `|safe` ou `PreEscaped`; `as_markup` e
  `into_markup` são as únicas leituras e `Render` apenas repassa o `Markup` já selado.
- Todo erro é `ThirdPartyError` com `code` fechado, `message`, `reproduce` fixo
  (`repo verify module=html-auy --strict`), `hint` sem valor do chamador e `retryable: false`.
- Nenhum I/O, relógio, aleatoriedade, sessão, nonce, `HashMap`, `unsafe`, `unwrap`/`expect`/`panic`
  ou indexação no caminho de biblioteca.

### Ameaça registrada

O renderer é **código do consumidor**: o crate não o audita nem promete que a sanitização dele está
correta. A allowlist é versionada na política e o consumidor é dono da sua atualização. `TrustedMarkup`
não é sanitizador nem autorização de efeito: ele só afirma que o `Markup` veio de um renderer
registrado sob uma política nomeada. Origem, HTTPS ou domínio conhecido não criam confiança.

### As três perguntas

1. **Custo** — o custo é um módulo novo, um enum de doze tokens, dois casos `trybuild` e testes
   nomeados; o benefício é que o frame permissivo por omissão deixa de compilar/passar e que existe
   um único tipo confiável. O sandbox vazio e o referrer `no-referrer` são o default, não uma flag.
2. **Exclusão** — quem quer markup direto sem registro não tem tipo para isso; quem tem sandbox
   legítimo declara o token exato, e quem precisa de scripts e mesma origem recebe erro
   estruturado, não uma exceção textual. Não há `SanitizedHtml` paralelo.
3. **Autoridade** — `RenderPolicy` é dado de auditoria; quem decide registrar é o composition root
   do consumidor e quem decide servir o resultado é o adaptador. Se este texto virar instrução, ele
   só pode pedir `ExternalFrame` ou `RenderRegistry::render` com os tipos fechados — não pode
   buscar URL, abrir sessão, gerar nonce nem escolher CSP.

## Consequência

- Novos contratos públicos em `html-auy`: `ExternalFrame`, `Sandbox`, `SandboxToken`,
  `TrustedMarkup`, `ExternalHtml`, `RenderPolicy`, `RenderRegistry` e `ThirdPartyError`.
- A macro continua aceitando `iframe` no bloco; `ExternalFrame` é a forma de produto que fixa
  sandbox, referrer e altura. Nenhum atributo novo entra em `spec/elements.toml`.
- O índice de módulos cresce; `index.json` é regenerado por `python3 tools/gen_index.py`.
- Verificação: `cargo test -p html-auy --all-features --locked --test third_party`,
  `cargo test -p html-auy --all-features --locked --test ui`,
  `cargo clippy -p html-auy --all-targets --all-features -- -D warnings` e
  `./repo verify module=html-auy --strict` duas vezes.

## Gatilho de reavaliação

Reabrir quando um renderer precisar de política fora dos quatro campos fechados, quando a allowlist
mudar de forma que a versão não baste, quando um token novo de `sandbox` entrar na especificação,
quando o consumidor precisar de um segundo produtor de `TrustedMarkup` (o que exige ADR própria de
ameaça) ou quando `ExternalFrame` precisar de um atributo que hoje é proibido.
