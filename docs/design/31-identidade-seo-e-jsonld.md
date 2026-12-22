# Identidade de página, metadados e grafo JSON-LD

**Status: contrato.** Documento de design verificado por `./repo verify module=html-auy --strict`; o que depende de navegador real permanece `manual pendente`.


> Estado: a **emissão** de metadados já é contrato (`ShellData`/`Page`); o **grafo de entidades**
> é proposta e pertence ao root `auy`. Este documento fixa a fronteira e as lacunas; nenhum campo
> novo entra aqui sem ADR, golden e invariante no mesmo diff.

## 1. O que é "canônico" nesta camada

Não há path de arquivo. Há duas identidades que precisam concordar:

```text
RouteSpec ──> Href ──┬──> <link rel="canonical"> / og:url
                     └──> JSON-LD "url" / "@id" da página

Organization/WebSite/Person ──> @id estável no root ──> referenciado por @id nas páginas
```

O `html-auy` é dono da **forma e do escape**; o root `auy` é dono do **vocabulário e do grafo**;
o `router-auy` é dono da **URL**; o `template-auy` monta de forma determinística; o `db-auy`
guarda os fatos.

## 2. O que já existe

| Superfície | Contrato atual | Onde |
|---|---|---|
| `<title>`, description, robots, canonical, manifest, hreflang, Open Graph | `ShellData` com tipos fechados | [`06-shell-e-tema.md`](06-shell-e-tema.md) |
| JSON-LD | `JsonLd::try_graph` + `ShellData::schemas(impl IntoIterator<Item = JsonLd>)` | [`07-js-e-assets.md`](07-js-e-assets.md) §6 |
| Robustez | `Robots` tipado | [ADR 0014](../adr/0014-robots-e-formatos-tipados.md) |
| PWA | `Pwa`, `PwaIcon`; manifesto é artefato do consumidor | [ADR 0015](../adr/0015-pwa-tipada.md) |
| Auditoria | `html_auy::audit::check` | [`04-validacao.md`](04-validacao.md) |

O `Page` emite a ordem canônica do `<head>`; `og:title`, `og:description` e `og:url` derivam do
documento, e só imagem e tipo são declarados. `JsonLd` escapa `<`, `>`, `&` e `'` sempre.

## 3. Regras de identidade

1. **Uma URL canônica.** `ShellData::canonical` é `ExternalUrl` e vem do `Href` da rota. Nunca de
   `Host`, de header do request ou de string montada na view.
2. **`@id` estável.** O `@id` de `Organization`, `WebSite` e `Person` é definido uma vez no root e
   referenciado, não repetido. `@id` de página deriva da URL canônica.
3. **Markup ≡ conteúdo visível.** JSON-LD só descreve o que a página mostra. É gate candidato do
   `audit`, não promessa de rich result.
4. **Um `@graph` por página.** A ordem é a do `Vec`; o root faz o merge entre grafo do site e grafo
   da página. O `html-auy` não conhece entidade de negócio.
5. **`sameAs` é absoluto e verificado.** A origem do dado é o `db-auy`/`auth-auy`; o root valida e
   monta.
6. **Composição explícita.** `schemas`, `alternates`, `assets` e `hints` somam ao documento;
   `replace_*` substitui. Um builder base pode ser reutilizado por partes sem perder o que já foi
   declarado.

## 4. Fronteira de responsabilidade

| Decisão | Dono | `html-auy` |
|---|---|---|
| Qual `rel`/`meta` existe e como escapa | `html-auy` | define e emite |
| Subconjunto Schema.org suportado | root `auy` | só valida JSON e escapa |
| `@id` base e merge de `@graph` | root `auy` | recebe `JsonLd` pronto |
| URL canônica e origem | `router-auy` | recebe `ExternalUrl` |
| Fatos de entidade | `db-auy` | não acessa |
| Identidade do autor | `auth-auy` | não acessa |
| Ordem e versão do grafo na saída | `template-auy` | emite no `Page` |

## 5. Lacunas

| Lacuna | Onde entra | Observação |
|---|---|---|
| `twitter:*` | `html-auy`, spec + tipo | hoje não existe; `og:*` é a base |
| Parse do JSON-LD no `audit` | `html-auy` | hoje o gate só isenta JSON-LD do check de script inline; o escape é garantido pelo tipo e o consumidor valida o grafo |
| `@graph` de site + página | root `auy` | não duplicar entidade em cada página |
| `@id` cross-page | root `auy` | exige registro de entidades |
| `sitemap.xml`/`robots.txt` | `router-auy` | ver [`09-arquivos-especiais.md`](https://github.com/auy-project/router-auy/blob/main/docs/design/09-arquivos-especiais.md) |

## 6. Não fazer

- Não criar builders para todo o Schema.org dentro do `html-auy`: o vocabulário é do root.
- Não criar registro de entidades nem `@id` global no `html-auy`.
- Não emitir JSON-LD de partial: metadado de identidade só em documento completo.
- Não aceitar `meta name="keywords"` como canal de SEO: o tipo é HTML válido, a política de uso é
  do consumidor e o `audit` pode sinalizar.
- Não prometer rich result, citação por IA ou posição: só semântica e evidência.

## 7. Critério de aceitação

`canonical` e `og:url` e `@id` de página derivam do mesmo `Href`; nenhum literal de URL em view;
`@graph` ordenado e versionado; JSON-LD só com conteúdo visível; `twitter:*`, `rel=icon` e
`rel=search` documentados na spec antes de existirem em código.
