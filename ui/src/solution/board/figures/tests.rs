use super::*;

#[test]
fn a_value_off_the_limit_never_prints_as_equal_to_it() {
    let texts = |value: &str, limit: &str| (value.to_owned(), limit.to_owned());
    assert_eq!(
        against(Method::ExpV1, 0.2000004, 0.2),
        texts("+0.2000004%", "0.2%")
    );
    assert_eq!(against(Method::ExpV1, 0.343, 0.2), texts("+0.34%", "0.2%"));
    assert_eq!(
        against(Method::BudgetV1, -0.001, 5.0),
        texts("0 ms", "5 ms")
    );
}

#[test]
fn a_limit_is_printed_as_it_is_set() {
    assert_eq!(limit(Method::ExpV1, 0.00001), "0.00001%");
}
