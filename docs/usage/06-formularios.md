[← Texto e i18n](05-texto-e-i18n.md) · [Índice](README.md) · [Próximo →](07-midia.md)

# 06 — Formulários

**Em uma frase.** `<form>` só existe por `Form::open`, e o token CSRF mora no **método**; os campos
existem por `Field`, que deriva `label`, `id`, `aria-describedby`, `aria-invalid` e `required` juntos.

## As duas portas

```rust
use html_auy::{
    Action, AttrVal, CsrfToken, Field, FieldName, FieldState, Form, Href, LUrl, Method, Text,
};

let action = Action::new(LUrl::new("/solicitacoes").expect("rota constante"));
let token = CsrfToken::new(csrf).expect("token não vazio");

let form = Form::open(
    &action,
    Method::Post(token),
    html! {
        (Field::text(FieldName::new("nome"), M::Name, &state.nome))
        button type="submit" { M::Send }
    },
);
```

`<form>` não está no vocabulário de `html!`. O caminho é:

1. montar os filhos como `Markup`;
2. chamar `Form::open` (ou `open_with_submit`) para dados comuns, ou `Form::upload` para arquivo;
3. inserir o resultado na view com `(form)`.

## Métodos e CSRF

| Método | `method` emitido | CSRF | `_method` |
|---|---|---|---|
| `Method::Get` | `get` | não | não |
| `Method::Post(token)` | `post` | sim (`_token`) | não |
| `Method::Put(token)` | `post` | sim | `put` |
| `Method::Patch(token)` | `post` | sim | `patch` |
| `Method::Delete(token)` | `post` | sim | `delete` |

- `CsrfToken::new("")` devolve `None`; não há formulário de escrita sem token.
- O crate **emite** o campo; validar o token e aplicá-lo à sessão é do servidor.
- `Form::open_with_submit(action, method, &SubmitKey, children)` acrescenta `_submit` para métodos
  não-GET. A chave é única por submissão; o servidor decide replay (`303` igual / `409` divergente).
- `Form::open` aceita apenas `Action` (`LUrl`, rota interna). Formulário para domínio externo não é
  representável.
- `Form::open` **não** recebe `class`/`id`/atributos extras. Para estilizar, use
  `open_with_class`/`upload_with_class` ou envolva o formulário:

```rust
html! {
    section class="form-shell" {
        (form)
    }
}
```

### Upload

Formulário com `<input type="file">` usa `enctype="multipart/form-data"` e um método de upload
fechado:

```rust
use html_auy::{Accept, Action, CsrfToken, Field, FieldName, FieldState, Form, LUrl, SubmitKey, UploadMethod};

let action = Action::new(LUrl::new("/arquivos").expect("rota interna"));
let token = CsrfToken::new(csrf).expect("csrf");
let key = SubmitKey::new("upload-2026-12-22-1").expect("chave de submissão");

let form = Form::upload_with_submit(
    &action,
    UploadMethod::Post(token),
    &key,
    html! {
        (Field::file(
            FieldName::new("arquivo"),
            M::Attachment,
            Accept::ALL,
            false,
            &FieldState::new(AttrVal::new("")).required(true),
        ))
        button type="submit" { M::Send }
    },
);
```

| Método de upload | `method` | `_method` | CSRF |
|---|---|---|---|
| `UploadMethod::Post(token)` | `post` | não | `_token` |
| `UploadMethod::Put(token)` | `post` | `put` | `_token` |
| `UploadMethod::Patch(token)` | `post` | `patch` | `_token` |

- `Form::upload`/`upload_with_class`/`upload_with_submit` aceitam **somente** `UploadMethod`:
  `Method::Get` e `Method::Delete` não representam envio de arquivo e não compilam; use
  `UploadMethod::new(method)` para converter um `Method` já validado (`None` em GET/DELETE).
- `Accept::ALL` reúne a allowlist de conteúdo de usuário (imagens, vídeo, áudio, PDF e zip). O
  navegador usa `accept` só como filtro de seleção; o servidor valida os bytes e tamanho.
- Para URL assinada de upload direto, o adaptador/`storage-auy` entrega a URL e o método; esse
  fluxo não é um `<form>` multipart (é `PUT` de bytes) e pertence ao composition root, não à view.
  O formulário nativo continua sendo a rota interna que emite a URL assinada e redireciona.

## `FieldState`: valor, obrigatoriedade, erro e ajuda

```rust
let nome = FieldState::new(AttrVal::new(&state.nome))
    .required(true)
    .help(Text::msg(M::HelpName))
    .error(Text::msg(M::ErrorName));

let aceite = FieldState::new(AttrVal::new("sim"))
    .checked(state.accepted);
```

| Builder | Efeito |
|---|---|
| `FieldState::new(AttrVal)` | valor atual; vazio quando não há |
| `.required(bool)` | `required` + `*` fora do `<label>` |
| `.checked(bool)` | `checked` para checkbox/radio |
| `.autocomplete(Autocomplete)` | token validado de `autocomplete` (`one-time-code`, `username webauthn`, …) |
| `.inputmode(InputMode)` | `inputmode` tipado (`numeric`, `text`, …) em `<input>` de texto/OTP |
| `.enterkeyhint(EnterKeyHint)` | `enterkeyhint` tipado (`done`, `next`, `send`, …) |
| `.spellcheck(bool)` | `spellcheck="true"`/`"false"`; padrão não emite |
| `.autocapitalize(Autocapitalize)` | `autocapitalize` tipado; padrão não emite |
| `.autocorrect(Autocorrect)` | `autocorrect` tipado; padrão não emite |
| `.autofocus(bool)` | `autofocus` booleano; o `audit` cobra no máximo um no documento |
| `.error(Text)` | `aria-invalid="true"` + `aria-describedby` + `<span id="…-error">` |
| `.help(Text)` | `aria-describedby` + `<span id="…-help">` |

`Field::input(..., InputType::Password, ...)` **nunca** emite `value=` no HTML, mesmo recebendo
`FieldState::new(AttrVal::new("segredo"))`: o valor atual de senha não deve voltar para o documento.

O erro e a ajuda são `Text`; não há `String` cru. O `*` de obrigatório fica fora do `<label>` para
não entrar no nome acessível.

### Autenticação, OTP e passkey

```rust
use html_auy::{
    AttrVal, Autocapitalize, Autocomplete, Autocorrect, EnterKeyHint, Field, FieldName, FieldState,
    InputMode, InputType,
};

let otp = FieldState::new(AttrVal::new(""))
    .autocomplete(Autocomplete::parse("one-time-code").expect("token"))
    .inputmode(InputMode::Numeric)
    .enterkeyhint(EnterKeyHint::Done)
    .spellcheck(false)
    .autocapitalize(Autocapitalize::None)
    .autocorrect(Autocorrect::Off)
    .autofocus(true)
    .required(true);

let codigo = Field::input(FieldName::new("codigo"), M::Code, InputType::Text, &otp);

let senha = Field::input(
    FieldName::new("senha"),
    M::Password,
    InputType::Password,
    &FieldState::new(AttrVal::new(""))
        .autocomplete(Autocomplete::parse("current-password").expect("token")),
);
```

- Os seis atributos de autenticação/teclado são tipos fechados; não há `String` livre para
  `inputmode`, `enterkeyhint`, `autocapitalize` ou `autocorrect`.
- `inputmode`/`enterkeyhint` só são emitidos em `<input>` de texto; `spellcheck`,
  `autocapitalize`, `autocorrect` e `autofocus` aparecem nos campos editáveis compatíveis.
- `Field::input(..., InputType::Password, ...)` **nunca** emite `value=`: o valor atual da senha não
  volta ao HTML; use `Autocomplete::parse("current-password")`/`"new-password"` ou `"username webauthn"`
  no fluxo de passkey.
- `autofocus` na macro `html!` também é booleano (`autofocus=(true)`/`(false)`); o `audit` acusa
  `autofocus_unique` quando há mais de um no documento final.

## Campos

### Texto, e-mail, data, número, etc.

```rust
let nome = Field::text(FieldName::new("nome"), M::Name, &nome);
let email = Field::input(
    FieldName::new("email"),
    M::Email,
    InputType::Email,
    &FieldState::new(AttrVal::new(&state.email))
        .autocomplete(Autocomplete::parse("email").expect("token")),
);
```

`Field::text` é `Field::input(..., InputType::Text, ...)`. `InputType` cobre os 12 tipos nativos que não exigem validação de valor; `color` e `range` usam `Field::color`/`Field::range` com `ColorValue`/`RangeValue`:
`Text`, `Email`, `Tel`, `Url`, `Search`, `Password`, `Number`, `Date`, `Time`, `DateTimeLocal`,
`Month`, `Week`.

O HTML de `Field::text("nome", "Nome", state)` é, em forma canônica:

```html
<div><label for="f-nome">Nome</label><span aria-hidden="true">*</span><input type="text" id="f-nome" name="nome" value="Ana" required aria-describedby="f-nome-help f-nome-error"><span id="f-nome-help">Como no documento</span><span id="f-nome-error">Informe o nome completo</span></div>
```

- `FieldName::new("nome")` normaliza o `name` e deriva `id="f-nome"`.
- `name` é o nome de submissão; `id` é `f-` + nome normalizado.
- `aria-describedby` liga ajuda e erro na ordem; não escreva esses ids à mão.
- `autocomplete` só sai de `Autocomplete::parse`; não aceita string livre. Para passkey, `username webauthn` é um valor válido.

### `select`

```rust
use html_auy::{AttrVal, SelectOption};

let opcoes = [
    SelectOption::new(AttrVal::new("sp"), Text::msg(M::SaoPaulo)).selected(state.uf == "sp"),
    SelectOption::new(AttrVal::new("rj"), Text::msg(M::RioDeJaneiro)),
];

let select = Field::select(
    FieldName::new("uf"),
    M::State,
    &opcoes,
    &FieldState::new(AttrVal::new("")),
).expect("há opção selecionável");
```

- O estado inicial é `SelectOption::selected(true)`, não `FieldState.value`.
- `Field::select` devolve `None` se **todas** as opções estão `disabled` ou a lista está vazia.
- Opções `disabled` e `selected` são propriedades da opção.
- O `select` não emite `size`; o tamanho visual é CSS.

### `textarea`

```rust
let descricao = Field::textarea(
    FieldName::new("descricao"),
    M::Description,
    &FieldState::new(AttrVal::new(&state.description))
        .required(true)
        .help(Text::msg(M::HelpDescription)),
);
```

O valor vai como **texto filho**, não como `value` (que `<textarea>` ignora).

### `file`

```rust
use html_auy::Accept;

let anexo = Field::file(
    FieldName::new("anexo"),
    M::Attachment,
    Accept::IMAGES_AND_PDF,
    true,
    &FieldState::new(AttrVal::new("")).required(true),
);
```

`Field::file` nunca emite `value`; `accept` é um `Accept` tipado (allowlist fechada, nunca string
livre) e `multiple` é explícito. `Accept::ALL` cobre toda a allowlist de conteúdo de usuário.

### Checkbox e grupos

```rust
use html_auy::{AttrVal, ChoiceOption};

let aceite = Field::checkbox(
    FieldName::new("aceite"),
    M::Accept,
    &FieldState::new(AttrVal::new("sim")).checked(state.accepted),
);

let canais = [
    ChoiceOption::new(AttrVal::new("email"), Text::msg(M::Email)).checked(state.email),
    ChoiceOption::new(AttrVal::new("telefone"), Text::msg(M::Phone)),
];

let contato = Field::radio_group(
    FieldName::new("contato"),
    M::Contact,
    &canais,
    &FieldState::new(AttrVal::new("")).required(true),
).expect("há opção");
```

- `checkbox` usa `FieldState::checked`; valor só é emitido se não vazio.
- `checkbox_group` emite `<fieldset>` + `<legend>`, ids `f-<nome>-<índice>` e `name="<nome>[]"`.
- `radio_group` emite o mesmo, mas `name="<nome>"` sem colchetes.
- Em grupo, `required` do estado vira `aria-required` no `fieldset`; no rádio, também `required` em
  cada input.
- Grupo sem opção selecionável devolve `None`.

## Re-render de validação (422)

O crate não decide status HTTP. O padrão do consumidor é:

```rust
let nome = FieldState::new(AttrVal::new(&submitted.nome))
    .required(true)
    .error(Text::msg(M::ErrorName));

let form = Form::open(&action, Method::Post(token), html! {
    div role="alert" {
        a href="/solicitacoes#f-nome" { M::FixName }
    }
    (Field::text(FieldName::new("nome"), M::Name, &nome))
    button type="submit" { M::Send }
});
```

Regras:

- `422`: re-renderize **o mesmo formulário**, com valores submetidos, erros por campo e um resumo
  `role="alert"` com links para os ids `f-…`.
- `303`: sucesso de escrita; `Location` para a próxima tela.
- `400`: corpo malformado; `409`: conflito/replay divergente.
- O corpo de erro não é uma página genérica: o usuário precisa ver e corrigir o que enviou.

## Segurança e limites

- `CsrfToken` só garante que o campo foi emitido; a validação é do servidor.
- `FieldName` normaliza o nome, mas nomes de campo devem vir do schema, não de entrada arbitrária.
- `Field` não aceita `class`/`style`/atributos extras; estilize por `name`/`id` ou envolva o campo.
- `Field::file` não valida tipo/tamanho; isso é do servidor.
- `FieldState::error` mostra a mensagem; a decisão de exibir ou não é sua.
- O resumo `role="alert"` deve existir só quando há erro real; `role="alert"` estático não é
  anunciado.

## Erros comuns

| Sintoma | Correção |
|---|---|
| `form` não compila em `html!` | use `Form::open`/`Form::upload` e `(form)` |
| `Form::upload` não aceita `Method::Get`/`Delete` | use `UploadMethod::Post/Put/Patch(token)` |
| `Field::file` não aceita `AttrVal` | use `Accept::…`; o tipo está documentado acima |
| `CsrfToken::new` devolve `None` | token vazio; gere um token real |
| `Field::select` devolve `None` | todas as opções `disabled` ou lista vazia |
| `select` não mostra o valor salvo | marque `SelectOption::selected(true)`; `FieldState.value` não seleciona |
| `aria-describedby` aponta para id inexistente | use `Field::*`; o id `f-…` é derivado |
| erro não aparece | `FieldState::error(Text)` precisa ser passado ao `Field` |
| checkbox não envia | `name` do checkbox é o nome; grupo usa `[]` |

---

[← Texto e i18n](05-texto-e-i18n.md) · [Índice](README.md) · [Próximo →](07-midia.md)
