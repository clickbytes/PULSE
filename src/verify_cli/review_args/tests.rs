use super::*;

fn parse(pairs: &[(&str, &str)]) -> Result<(ReviewRecord, usize)> {
    let mut args = pairs.iter().copied().collect();
    let record = take(&mut args)?;
    Ok((record, args.len()))
}

#[test]
fn absent_options_leave_the_record_empty_and_other_arguments_alone() {
    let (record, left) = parse(&[("--reason", "because")]).unwrap();
    assert!(record.is_empty());
    assert_eq!(left, 1);
}

#[test]
fn every_declaration_is_read() {
    let (record, left) = parse(&[
        ("--reviewed", "raw_data, analysis"),
        ("--meaning", "approved"),
        ("--result", "issues_found"),
        ("--issue", "one row is wrong"),
    ])
    .unwrap();
    assert_eq!(left, 0);
    assert_eq!(
        record.reviewed,
        Some([ReviewedMaterial::RawData, ReviewedMaterial::Analysis].into())
    );
    assert_eq!(record.meaning, Some(SignatureMeaning::Approved));
    assert_eq!(
        record.result,
        Some(ReviewResult::IssuesFound {
            issues: vec!["one row is wrong".into()]
        })
    );
}

#[test]
fn unknown_words_and_half_given_findings_are_refused() {
    for pairs in [
        &[("--reviewed", "everything")][..],
        &[("--meaning", "seen")],
        &[("--result", "fine")],
        &[("--result", "issues_found")],
        &[("--issue", "text")],
        &[("--result", "no_issues_found"), ("--issue", "text")],
    ] {
        assert!(parse(pairs).is_err(), "{pairs:?}");
    }
}
