//! Scenario 'Ada page shows the plain call first': `docs/ada.md` shows the plain call before the
//! first word about uncertainty, then a later section with both calls and the note, and the
//! sentence that plain calls do not change. The Ada checks run in `ada/check.sh`.

#[test]
fn ada_page_shows_the_plain_call_first() {
    let page = include_str!("../docs/ada.md");
    let plain = page.find("### Thin_Lens").expect("plain function entry");
    let word = page
        .to_lowercase()
        .find("uncertain")
        .expect("a section about uncertainty");
    assert!(
        plain < word,
        "the plain call comes before the first word about uncertainty"
    );
    let section = &page[page.find("## Numbers with an uncertainty").unwrap()..];
    assert!(section.contains("M.Thin_Lens (0.5)"));
    assert!(section.contains("M.Thin_Lens ((0.5, 0.01))"));
    assert!(section.contains("near_limit"));
    assert!(section.contains("Plain calls do not change"));
}

#[test]
fn ada_gate_runs_the_uncertain_checks() {
    let check = include_str!("../ada/check.sh");
    assert!(check.contains("uncertain_check"));
}
