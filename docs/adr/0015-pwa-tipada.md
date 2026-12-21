# ADR 0015 — PWA tipada no shell

- Status: aceito
- Data: 2026-12-11

## Contexto

`theme-color`, `apple-mobile-web-app-capable`, ícones de manifesto e a referência ao `/sw.js` eram
roadmap (U1). O consumidor não pode escrever esses metadados como string livre sem transformar a
fronteira tipada em markup cru; ao mesmo tempo, o crate não pode prometer registro de service worker
nem instalação sem JS executável.

## Decisão

1. `Pwa::new(light, dark)` recebe duas `ColorValue` validadas. `ShellData::pwa(Pwa)` emite, nessa
   ordem fixa após `description`/`robots`: `<meta name="theme-color" content="light"
   media="(prefers-color-scheme: light)">`, o equivalente `dark`, e
   `<meta name="apple-mobile-web-app-capable" content="yes">`.
2. `apple-mobile-web-app-capable` entra no enum `meta.name` de `spec/elements.toml`; as tabelas são
   regeneradas. Nenhum enum de `meta.content` é criado.
3. `IconPurpose::{Any, Maskable, Monochrome}`, `IconSize` (com `PX192`/`PX512`) e `PwaIcon` são
   tipos para o **manifesto gerado pelo consumidor**. O crate não emite `<link rel="icon">` com
   `purpose` e não inventa tamanho. `Pwa::theme_color()`/`background_color()` derivam da cor light;
   a cor dark só alimenta o `<meta>`.
4. `ServiceWorker` é uma referência tipada à URL fixa `/sw.js`, sem hash. Cache/`no-cache`, ETag,
   registro e atualização são do consumidor. Nenhum módulo JS é criado pelo crate.
5. `delivery.pwa` continua `bloqueado` enquanto U2 estiver em aberto (ADR 0016).

## Consequências

- Golden prova a ordem light → dark → apple; nenhuma cor arbitrária atravessa a fronteira.
- Custo: o consumidor serializa o manifesto e registra o service worker no próprio módulo hasheado.
- Verificação: `tests/pwa.rs`, `tests/page.rs`, `python3 tools/gen_spec.py --check` e
  `python3 tools/validate_spec.py`.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Emitir `<link rel="icon">` com `purpose` | `purpose` é campo do manifesto, não atributo HTML |
| Gerar o manifesto no crate | exigiria serialização/dependência e uma segunda verdade sobre o tema |
| Registrar `/sw.js` com script do crate | conflita com regra 6 (sem `<script>` inline/on*) e com D13 |
| Cor único light/dark como `AttrVal` | permitiria valor fora do alfabeto CSS validado |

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
