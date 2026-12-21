# Referência derivada

**Status: derivado.** Nunca edite estes arquivos à mão sem regenerar e comparar por bytes.

- [`api.txt`](api.txt) — superfície pública observável dos crates do workspace.
- [`divergencias.md`](divergencias.md) — bordas em que o contrato mais óbvio não vale.
- [`matriz-aceitacao.md`](matriz-aceitacao.md) — comandos/verbos públicos e seus testes.

O gerador é `tools/gen_ref.py`; `./repo verify module=html-auy --strict` compara os derivados e
falha se eles divergirem da fonte.
