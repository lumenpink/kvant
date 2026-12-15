use std::fs;
use std::path::Path;

#[test]
fn test_github_workflow_mirrors_canonical_checks_only() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let github_yml = manifest_dir.join(".github/workflows/ci.yml");

    assert!(
        github_yml.is_file(),
        ".github/workflows/ci.yml deve existir (espelho de checks pro GitHub Actions)"
    );

    let content = fs::read_to_string(&github_yml).expect("ler .github/workflows/ci.yml");

    assert!(
        content.contains("runs-on: ubuntu-latest"),
        "workflow do GitHub deve usar 'runs-on: ubuntu-latest'"
    );
    assert!(
        content.contains("github.server_url == 'https://github.com'"),
        "job deve ter guarda de server_url pra ser no-op se a Forgejo ler o arquivo"
    );
    assert!(
        content.contains("ghcr.io/lumenpink/gost-ci-cross"),
        "checks devem rodar na imagem hermetica publicada no GHCR"
    );

    // Equivalencia com o job de checks do workflow canonico da Gambi.
    let canonical = fs::read_to_string(manifest_dir.join(".forgejo/workflows/ci.yml"))
        .expect("ler .forgejo/workflows/ci.yml");
    for cmd in [
        "cargo fmt --check",
        "cargo clippy --all-targets -- -D warnings",
        "cargo test --all-targets",
        "cccp check --strict",
    ] {
        assert!(
            canonical.contains(cmd),
            "workflow canonico deve conter '{cmd}'"
        );
        assert!(
            content.contains(cmd),
            "workflow do GitHub deve espelhar o comando '{cmd}' do canonico"
        );
    }

    // Sem segredos, sem deploy, sem registro local: publicar e so na Gambi.
    for forbidden in [
        "secrets.",
        "deploy-banca",
        "cccp package upload",
        "gambi.2lp.in/lumen/gost-ci-cross",
        "GAMBI_2LP_IN_TOKEN",
        "cargo publish",
    ] {
        assert!(
            !content.contains(forbidden),
            "workflow do GitHub nao deve conter '{forbidden}'"
        );
    }
}
