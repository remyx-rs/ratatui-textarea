use ratatui_textarea::TextAreaState;

// Regression test for #4
#[test]
fn disable_history() {
    let mut t = TextAreaState::new("");
    t.set_max_histories(0);
    assert!(t.insert_str("hello"));
    assert_eq!(t.lines(), ["hello"]);
}
