use potoo_linotte_interpreter::execute;

#[test]
fn indexing_preserves_surrogates_and_reports_out_of_bounds() {
    let mut output = Vec::new();
    execute(
        "texte est un texte valant chr(55296)\naffiche ascii(texte{0})",
        &mut output,
    )
    .unwrap();
    assert_eq!(output, b"55296\n");

    let error = execute(
        "texte est un texte valant \"😀\"\naffiche texte{2}",
        &mut Vec::new(),
    )
    .unwrap_err();
    assert!(error.message.contains("indice hors limites"));
}
