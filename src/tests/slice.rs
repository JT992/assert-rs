use crate::*;

#[test]
fn is_sorted() -> impl Assertion {
    multi_assert!(
        assert_that!([1, 2, 2, 9].as_slice()).is_sorted(),
        assert_that!([0].as_slice()).is_sorted(),
        assert_that!([].as_slice()).is_sorted(),
    )
}

#[test]
fn isnt_sorted() -> impl Assertion {
    multi_assert!(#[dyn]
        assert_that!([1, 3, 2, 4].as_slice())
            .is_sorted()
            .should_fail(),
        assert_that!([0.0, 1.0, f32::NAN].as_slice())
            .is_sorted()
            .should_fail()
    )
}

#[test]
fn is_not_sorted() -> impl Assertion {
    multi_assert!(#[dyn]
        assert_that!([1, 3, 2, 4].as_slice()).is_not_sorted(),
        assert_that!([0.0, 1.0, f32::NAN].as_slice()).is_not_sorted()
    )
}

#[test]
fn isnt_not_sorted() -> impl Assertion {
    multi_assert!(
        assert_that!([1, 2, 2, 9].as_slice())
            .is_not_sorted()
            .should_fail(),
        assert_that!([0].as_slice()).is_not_sorted().should_fail(),
        assert_that!([].as_slice()).is_not_sorted().should_fail(),
    )
}

#[test]
fn is_sorted_by() -> impl Assertion {
    assert_that!([1, 2, 2, 9].as_slice()).is_sorted_by(|a, b| a <= b)
}

#[test]
fn isnt_sorted_by() -> impl Assertion {
    assert_that!([1, 2, 2, 9].as_slice())
        .is_sorted_by(|a, b| a < b)
        .should_fail()
}

#[test]
fn is_not_sorted_by() -> impl Assertion {
    assert_that!([1, 2, 1, 9].as_slice()).is_not_sorted_by(|a, b| a <= b)
}

#[test]
fn isnt_not_sorted_by() -> impl Assertion {
    assert_that!([1, 2, 2, 9].as_slice())
        .is_not_sorted_by(|a, b| a <= b)
        .should_fail()
}

#[test]
fn is_sorted_by_key() -> impl Assertion {
    assert_that!(["c", "bb", "aaa"].as_slice()).is_sorted_by_key(|s| s.len())
}

#[test]
fn isnt_sorted_by_key() -> impl Assertion {
    assert_that!([-2_i32, -1, 0, 3].as_slice())
        .is_sorted_by_key(|s| s.abs())
        .should_fail()
}

#[test]
fn is_not_sorted_by_key() -> impl Assertion {
    assert_that!([-2_i32, -1, 0, 3].as_slice()).is_not_sorted_by_key(|s| s.abs())
}

#[test]
fn isnt_not_sorted_by_key() -> impl Assertion {
    assert_that!(["c", "bb", "aaa"].as_slice())
        .is_not_sorted_by_key(|s| s.len())
        .should_fail()
}
