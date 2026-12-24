//! Scenario 'Fortran page shows the plain call first': `fortran/README.md` shows the plain call
//! before the first word about uncertainty, then a later section with both calls and the note, and
//! the sentence that plain calls do not change. The Fortran checks run in `fortran/check.sh`.

#[test]
fn fortran_page_shows_the_plain_call_first() {
    let page = include_str!("../fortran/README.md");
    let plain = page
        .find("call rayleigh_range(0.001_c_double")
        .expect("plain call");
    let word = page
        .to_lowercase()
        .find("uncertain")
        .expect("a section about uncertainty");
    assert!(
        plain < word,
        "the plain call comes before the first word about uncertainty"
    );
    let section = &page[page.find("## Numbers with an uncertainty").unwrap()..];
    assert!(section.contains("! Plain call."));
    assert!(section.contains("! Uncertain call"));
    assert!(section.contains("near_limit"));
    assert!(section.contains("Plain calls do not change"));
}

#[test]
fn fortran_gate_runs_the_uncertain_checks() {
    let gate = include_str!("../tools/gate.sh");
    assert!(gate.contains("fortran/check.sh"));
    let fpm = include_str!("../fortran/fpm.toml");
    assert!(fpm.contains("check_uncertain"));
}

#[test]
fn fortran_uncertain_scope_is_recorded() {
    let scope = include_str!("../docs/uncertainty-scope.md");
    assert!(scope.contains("Fortran: `rayleigh_range`"));
}
