# ADR 0028 — `llms-full.txt` único e exceção de tamanho

- Status: aceito
- Data: 2026-12-21

## Gatilho

O gate `size.file_length` recusa arquivos editáveis acima de 500 linhas, mas a release `0.2.3`
exige um único `llms-full.txt` com todas as seções §1–§18 e proíbe `llms-full-part2.txt`. O arquivo
tem 832 linhas e não é gerado por nenhum script.

## Pedido

Manter `llms-full.txt` como pacote único de contexto para agentes/LLM, sem split em part2, sem
fingir que o arquivo é gerado (`@generated` falso) e sem aumentar o limite para os demais arquivos
editáveis.

## População afetada

Agentes e mantenedores que consomem o contexto LLM em um único arquivo; revisores do gate de
tamanho, que continuam protegidos para código, testes, ADRs e demais documentos.

## Oráculo

`derived`: `bash tools/check-file-length.sh .` deve aceitar apenas o nome exato `llms-full.txt`
acima de 500 linhas e continuar recusando qualquer outro arquivo editável acima do limite;
`tools/verify_self_test.py` cobre os dois lados (501 linhas rejeitado em `big.md`, 501 linhas
aceito em `llms-full.txt`).

## Contraexemplo

Manter `llms-full-part2.txt` e a referência de continuação em `llms-full.txt`; ou remover a exceção
e deixar `size.file_length` vermelho na release; ou marcar `llms-full.txt` como `@generated` sem
gerador.

## Alternativa real

Dividir o contexto em part2: rejeitado pelo pedido de produto e pelo custo de leitura para o
consumidor. Marcar `@generated` sem gerador: rejeitado porque mentiria sobre a proveniência do
texto. Elevar o limite global: rejeitado porque permitiria arquivos de código e documentação
inchados.

## Escolha

`tools/check-file-length.sh` isenta apenas o nome de arquivo `llms-full.txt` (via
`basename`), com comentário apontando esta ADR; todo o restante permanece no limite de 500 linhas.
`llms-full.txt` continua editável e revisado como documento, não como artefato gerado.

## Consequência

A release consegue manter o contexto LLM em um único arquivo sem desligar o gate de tamanho para
os demais arquivos. O teste adversarial de `verify --self-test` passa a provar também a exceção.
`llms-full.txt` precisa continuar curado manualmente e não pode crescer por cópia de conteúdo.

## Não provado

A exceção não mede qualidade, atualidade nem cobertura do contexto; também não impede que outros
arquivos sejam renomeados para `llms-full.txt` por engano. A revisão de conteúdo continua humana.

## Gatilho de reavaliação

Mudança no limite global de linhas, criação de um gerador real para `llms-full.txt` ou pedido para
outro arquivo único de contexto com exceção semelhante.
