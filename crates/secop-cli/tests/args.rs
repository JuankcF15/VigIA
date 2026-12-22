use std::path::PathBuf;

use secop_cli::args::{parse_import_by_code_options, parse_import_options, parse_limit};

#[test]
fn parses_a_limited_fetch_command() {
    let limit = parse_limit(vec!["--limit".to_owned(), "3".to_owned()].into_iter())
        .expect("valid limit should be accepted");

    assert_eq!(limit, Some(3));
}

#[test]
fn rejects_zero_limit() {
    let error = parse_limit(vec!["--limit".to_owned(), "0".to_owned()].into_iter())
        .expect_err("zero should be rejected");

    assert!(error.to_string().contains("between 1 and 50000"));
}

#[test]
fn parses_import_by_code_options_with_output() {
    let options = parse_import_by_code_options(
        vec![
            "--code".to_owned(),
            "CO1.REQ.8844170".to_owned(),
            "--output".to_owned(),
            "tmp/process.json".to_owned(),
        ]
        .into_iter(),
    )
    .expect("valid process code should be accepted");

    assert_eq!(options.code, "CO1.REQ.8844170");
    assert_eq!(options.output, PathBuf::from("tmp/process.json"));
}

#[test]
fn parses_import_options_with_offset_limit_and_output() {
    let options = parse_import_options(
        vec![
            "--offset".to_owned(),
            "100".to_owned(),
            "--limit".to_owned(),
            "25".to_owned(),
            "--output".to_owned(),
            "tmp/processes.json".to_owned(),
        ]
        .into_iter(),
    )
    .expect("valid import options should be accepted");

    assert_eq!(options.offset, 100);
    assert_eq!(options.limit, Some(25));
    assert_eq!(options.output, PathBuf::from("tmp/processes.json"));
}
