# CI e espelho no GitHub

Contrato permanente de como a CI do kvant se divide entre as duas forjas.

## Canônica

A forja canônica é a Gambi (`gambi.2lp.in/lumen/kvant`): tickets, PRs,
ciclo cccp e releases nascem e fecham lá. O GitHub
(`github.com/lumenpink/kvant`) é espelho público (vitrine) e runner
externo de checks, alimentado por push mirror da Gambi
(`sync_on_commit`, conferido sincronizado em 2026-12-15).

A virada de canônica pro GitHub é decisão separada, fora deste contrato:
enquanto ela não for tomada, issues e PRs vivem na Gambi.

## Workflows

- `.forgejo/workflows/ci.yml` — workflow canônico da Gambi. Roda o job de
  checks (`test`: fmt, clippy, testes e auditoria cccp, dentro da imagem
  hermética `gost-ci-cross` do registro local) e o job `deploy-banca`
  (build multiarch e publicação de artefatos e do site na Banca, só em
  push pra main ou tag `v*`). Não mover nem separar: o `deploy-banca` é
  CD interno e continua exclusivo deste arquivo.
- `.github/workflows/ci.yml` — espelho de checks pro GitHub Actions.
  Contém **somente** o job de checks, equivalente ao job `test` canônico,
  rodando no contêiner `ghcr.io/lumenpink/gost-ci-cross:latest` (a mesma
  imagem hermética, publicada no GHCR pela família gost-ci — gost-ci#66),
  sem segredos e sem nenhum job de publicação ou deploy. O job tem a
  guarda `if: github.server_url == 'https://github.com'`: se a Forgejo
  ler este arquivo pelo fallback, o job é pulado sem custo.

O Actions do espelho precisa estar habilitado no GitHub (repo criado por
push mirror nasce com Actions desabilitado; habilitado via API em
2026-12-15).

## Regra de sincronia

Quem muda o job de checks muda os dois arquivos no mesmo ciclo, mantendo
comandos e ordem idênticos. O teste `tests/github_workflow_test.rs` trava
a equivalência, a guarda, a imagem do GHCR e a ausência de segredos e de
deploy no workflow do GitHub.
