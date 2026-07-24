use super::*;

#[test]
fn succeed() -> impl Assertion {
    succeed!()
}

#[test]
fn fail() -> impl Assertion {
    fail!().should_fail()
}

#[test]
#[should_panic = "failed assertion was unwrapped:\nassertion starting at src/tests.rs:17:5 was forced fail"]
#[allow(clippy::unwrap_used, reason = "verifies that Assert::fail returns Err")]
fn fail_sanity_check() {
    fail!().unwrap();
}

#[test]
#[should_panic = "failed assertion was unwrapped:\nassertion expected to fail succeeded:\nassertion starting at src/tests.rs:27:5 was forced success"]
#[allow(
    clippy::unwrap_used,
    reason = "verifies that should_fail will fail on a success"
)]
fn should_fail_should_fail() {
    succeed!().should_fail().unwrap();
}

#[test]
fn shouldnt_fail_shouldnt_fail() -> impl Assertion {
    succeed!().should_fail().should_fail()
}

#[test]
fn is_equal_to() -> impl Assertion {
    assert_that!(1 + 2).is_equal_to(3)
}

#[test]
fn isnt_equal_to() -> impl Assertion {
    assert_that!("fruit").is_equal_to("egg").should_fail()
}

#[test]
fn is_not_equal_to() -> impl Assertion {
    assert_that!(2 + 3).is_not_equal_to(4000)
}

#[test]
fn isnt_not_equal_to() -> impl Assertion {
    assert_that!(5_u8.pow(2)).is_not_equal_to(25).should_fail()
}

#[test]
fn is_true() -> impl Assertion {
    assert_that!(true).is_true()
}

#[test]
fn isnt_true() -> impl Assertion {
    assert_that!(false).is_true().should_fail()
}

#[test]
fn is_false() -> impl Assertion {
    assert_that!(false).is_false()
}

#[test]
fn isnt_false() -> impl Assertion {
    assert_that!(true).is_false().should_fail()
}

#[test]
fn is_some() -> impl Assertion {
    assert_that!(Some("hi")).is_some()
}

#[test]
fn isnt_some() -> impl Assertion {
    assert_that!(i8::MIN.checked_abs()).is_some().should_fail()
}

#[test]
fn is_none() -> impl Assertion {
    assert_that!(3_u8.checked_div(0)).is_none()
}

#[test]
fn isnt_none() -> impl Assertion {
    assert_that!(Some(42)).is_none().should_fail()
}

#[test]
fn is_ok() -> impl Assertion {
    assert_that!(str::from_utf8(&[100])).is_ok()
}

#[test]
#[allow(invalid_from_utf8, reason = "yes i know")]
fn isnt_ok() -> impl Assertion {
    assert_that!(str::from_utf8(&[200])).is_ok().should_fail()
}

#[test]
#[allow(invalid_from_utf8, reason = "yes i know")]
fn is_err() -> impl Assertion {
    assert_that!(str::from_utf8(&[200])).is_err()
}

#[test]
fn isnt_err() -> impl Assertion {
    assert_that!(str::from_utf8(&[100])).is_err().should_fail()
}

#[test]
fn is_some_and() -> impl Assertion {
    assert_that!(8_u8.checked_div(4)).is_some_and(|a| a.copied().is_equal_to(2))
}

#[test]
fn isnt_some_and() -> impl Assertion {
    assert_that!(8_u8.checked_div(0))
        .is_some_and(|a| a.copied().is_equal_to(2))
        .should_fail()
}

#[test]
fn is_some_and_false() -> impl Assertion {
    assert_that!(8_u8.checked_div(4))
        .is_some_and(|a| a.copied().is_equal_to(83))
        .should_fail()
}

#[test]
fn is_none_or() -> impl Assertion {
    assert_that!(8_u8.checked_div(0)).is_none_or(|a| a.copied().is_equal_to(2))
}

#[test]
fn isnt_none_or_true() -> impl Assertion {
    assert_that!(8_u8.checked_div(4)).is_none_or(|a| a.copied().is_equal_to(2))
}

#[test]
fn is_none_or_false() -> impl Assertion {
    assert_that!(8_u8.checked_div(4))
        .is_none_or(|a| a.copied().is_equal_to(83))
        .should_fail()
}

#[test]
fn is_ok_and() -> impl Assertion {
    assert_that!(Ok::<u8, &str>(1 + 2)).is_ok_and(|o| o.copied().is_equal_to(3))
}

#[test]
fn isnt_ok_and() -> impl Assertion {
    assert_that!(Err::<u8, &str>("oh no"))
        .is_ok_and(|o| o.copied().is_equal_to(3))
        .should_fail()
}

#[test]
fn is_ok_and_false() -> impl Assertion {
    assert_that!(Ok::<u8, &str>(3 + 4))
        .is_ok_and(|o| o.copied().is_equal_to(5))
        .should_fail()
}

#[test]
fn isnt_ok_and_false() -> impl Assertion {
    assert_that!(Err::<u8, &str>("and the wheel spins and lands on France!"))
        .is_ok_and(|o| o.copied().is_equal_to(5))
        .should_fail()
}

#[test]
fn is_err_and() -> impl Assertion {
    assert_that!(Err::<u8, &str>("signed for: nut kick."))
        .is_err_and(|o| o.copied().map(str::len).is_equal_to(21))
}

#[test]
fn isnt_err_and() -> impl Assertion {
    assert_that!(Ok::<u8, &str>(42))
        .is_err_and(|o| {
            o.copied()
                .is_equal_to("somewhere sunrise begins another day")
        })
        .should_fail()
}

#[test]
fn is_err_and_false() -> impl Assertion {
    assert_that!(Err::<u8, &str>("horrible suffering"))
        .is_err_and(|o| o.copied().is_equal_to("eat fruit"))
        .should_fail()
}

#[test]
fn isnt_err_and_false() -> impl Assertion {
    assert_that!(Ok::<u8, &str>(250))
        .is_err_and(|o| {
            o.copied()
                .is_equal_to("chip pan fires have gone right out of fashion, haven't they?")
        })
        .should_fail()
}

#[test]
fn multi_assert() -> impl Assertion {
    multi_assert!(
        assert_that!(1 + 2).is_equal_to(3),
        assert_that!(3 + 4).is_equal_to(7)
    )
}

#[test]
fn multi_assert_fail_l() -> impl Assertion {
    multi_assert!(
        assert_that!(1 + 2).is_equal_to(3),
        assert_that!(3 + 4).is_equal_to(5)
    )
    .should_fail()
}

#[test]
fn multi_assert_fail_r() -> impl Assertion {
    multi_assert!(
        assert_that!(1 + 2).is_equal_to(2),
        assert_that!(3 + 4).is_equal_to(7)
    )
    .should_fail()
}

#[test]
fn multi_assert_fail_both() -> impl Assertion {
    multi_assert!(
        assert_that!(1 + 2).is_equal_to(2),
        assert_that!(3 + 4).is_equal_to(5)
    )
    .should_fail()
}

#[test]
fn multi_assert_many() -> impl Assertion {
    multi_assert!(
        assert_that!(1 + 2).is_equal_to(3),
        assert_that!(4).is_equal_to(6 - 2),
        assert_that!(23).is_equal_to(10 * 2 + 3),
        assert_that!(7).is_greater_than(5),
        assert_that!(42).is_not_equal_to(6),
    )
}

#[test]
fn multi_assert_many_fail() -> impl Assertion {
    multi_assert!(
        assert_that!(1 + 2).is_equal_to(3),
        assert_that!(4).is_equal_to(6 - 2),
        assert_that!(23).is_equal_to(10 * 2 + 4),
        assert_that!(7).is_greater_than(5),
        assert_that!(42).is_not_equal_to(6),
    )
    .should_fail()
}

#[test]
fn multi_assert_dyn() -> impl Assertion {
    multi_assert!(#[dyn]
        assert_that!(1 + 2).is_equal_to(3),
        assert_that!(true).is_false().should_fail(),
    )
}

#[test]
fn multi_assert_dyn_fail_l() -> impl Assertion {
    multi_assert!(#[dyn]
        assert_that!(1 + 2).is_equal_to(4),
        assert_that!(true).is_true(),
    )
    .should_fail()
}

#[test]
fn multi_assert_dyn_fail_r() -> impl Assertion {
    multi_assert!(#[dyn]
        assert_that!(1 + 2).is_equal_to(3),
        assert_that!(Ok::<&str, u8>("hi")).is_err(),
    )
    .should_fail()
}

#[test]
fn multi_assert_dyn_fail_both() -> impl Assertion {
    multi_assert!(#[dyn]
        assert_that!(Err::<&str, u8>(2)).is_ok(),
        assert_that!("hi").is_equal_to("hello"),
    )
    .should_fail()
}

#[test]
fn multi_assert_dyn_many() -> impl Assertion {
    multi_assert!(#[dyn]
        assert_that!(1 + 2).is_equal_to(3),
        assert_that!(true).is_false().should_fail(),
        assert_that!(true).is_true(),
        assert_that!(Ok::<&str, u8>("hi")).is_ok(),
        assert_that!(Err::<&str, u8>(2)).is_err(),
        assert_that!("hi").is_not_equal_to("hello"),
    )
}

#[test]
fn multi_assert_dyn_many_fail() -> impl Assertion {
    multi_assert!(#[dyn]
        assert_that!(1 + 2).is_equal_to(3),
        assert_that!(true).is_false().should_fail(),
        assert_that!(true).is_true(),
        assert_that!(Ok::<&str, u8>("hi")).is_err(),
        assert_that!(Err::<&str, u8>(2)).is_err(),
        assert_that!("hi").is_not_equal_to("hello"),
    )
    .should_fail()
}

#[test]
fn is_greater_than() -> impl Assertion {
    assert_that!(4).is_greater_than(3)
}

#[test]
fn is_not_greater_than() -> impl Assertion {
    multi_assert!(
        assert_that!(5).is_greater_than(5).should_fail(),
        assert_that!(5).is_greater_than(6).should_fail(),
    )
}

#[test]
fn is_less_than() -> impl Assertion {
    assert_that!(12).is_less_than(42)
}

#[test]
fn is_not_less_than() -> impl Assertion {
    multi_assert!(
        assert_that!(5).is_less_than(5).should_fail(),
        assert_that!(5).is_less_than(2).should_fail(),
    )
}

#[test]
fn is_greater_than_or_equal_to() -> impl Assertion {
    multi_assert!(
        assert_that!(4).is_greater_than_or_equal_to(3),
        assert_that!(42).is_greater_than_or_equal_to(42),
    )
}

#[test]
fn is_not_greater_than_or_equal_to() -> impl Assertion {
    assert_that!(5).is_greater_than_or_equal_to(6).should_fail()
}

#[test]
fn is_less_than_or_equal_to() -> impl Assertion {
    multi_assert!(
        assert_that!(4).is_less_than_or_equal_to(23),
        assert_that!(12).is_less_than_or_equal_to(12),
    )
}

#[test]
fn is_not_less_than_or_equal_to() -> impl Assertion {
    assert_that!(3).is_less_than_or_equal_to(1).should_fail()
}
