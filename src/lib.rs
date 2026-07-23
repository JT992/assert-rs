#![no_std]

/// A wrapper around some object that can be reasoned about.
///
/// Use [`Assert::that`] to construct an `Assert` and then use methods to make an [`Assertion`].
/// This can then be returned from the test or processed further (since `Assertion` is just
/// a type alias for Result).
#[derive(Debug, Clone, Copy)]
#[must_use = "this blank assertion will do nothing unless it is tested"]
pub struct Assert<T>(T);

/// An assertion that has been made about some object.
///
/// This can be returned from a test, short-circuited with the `?` operator, or chained with `Result` methods.
///
/// TODO: This will be turned into a trait with supertrait [`Display`](core::fmt::Display) so that it can print useful
/// error messages. Consider this API unstable.
pub type Assertion = Result<(), &'static str>;

/// Sealed extension trait that adds the [`should_fail`](ShouldFail::should_fail) method to [`Assertion`].
pub trait ShouldFail: sealed::Sealed {
    /// Assert that the prior assertion is invalid and should fail.
    ///
    /// # Errors
    ///
    /// This assertion will be `Err` if the prior assertion was `Ok`. Otherwise, it will be `Ok`.
    #[must_use]
    fn should_fail(self) -> Self;
}

#[doc(hidden)]
mod sealed {
    pub trait Sealed {}

    impl Sealed for super::Assertion {}
}

impl ShouldFail for Assertion {
    fn should_fail(self) -> Self {
        match self {
            Err(_) => Ok(()),
            Ok(()) => Err("should_fail assertion succeeded"),
        }
    }
}

macro_rules! binary_condition {
    ($this:ident, $other:ident, |$lhs:ident, $rhs:ident| $condition:expr) => {
        $this.matches_binary_condition_with_msg(
            $other,
            |$lhs, $rhs| $condition,
            concat!("assertion `", stringify!($condition), "` failed"),
        )
    };
}

macro_rules! unary_condition {
    ($this:ident, |$x:ident| $condition:expr) => {
        $this.matches_unary_condition_with_msg(
            |$x| $condition,
            concat!("assertion `", stringify!($condition), "` failed"),
        )
    };
}

impl Assert<()> {
    /// Unconditionally make an invalid assertion.
    ///
    /// # Errors
    ///
    /// This method will always error.
    pub const fn fail() -> Assertion {
        Err("assertion was immediate fail")
    }

    /// Unconditionally make an valid assertion.
    ///
    /// # Errors
    ///
    /// This method will never error.
    pub const fn succeed() -> Assertion {
        Ok(())
    }
}

impl<T> Assert<T> {
    pub const fn that(val: T) -> Self {
        Self(val)
    }

    /// Make an assertion about this object using a unary operator.
    /// A default error message will be used if the assertion fails.
    ///
    /// # Errors
    ///
    /// `Err` if the provided closure returns false.
    pub fn matches_unary_condition<F>(self, f: F) -> Assertion
    where
        F: FnOnce(T) -> bool,
    {
        self.matches_unary_condition_with_msg(f, "unary assertion failed")
    }

    /// Make an assertion about this object using a unary operator.
    ///
    /// # Errors
    ///
    /// `Err` if the provided closure returns false.
    pub fn matches_unary_condition_with_msg<F>(self, f: F, fail_msg: &'static str) -> Assertion
    where
        F: FnOnce(T) -> bool,
    {
        if f(self.0) { Ok(()) } else { Err(fail_msg) }
    }

    /// Make an assertion about this object using a binary operator.
    /// A default error message will be used if the assertion fails.
    ///
    /// Before using this method, check that no other method to test your
    /// assertion has been provided.
    ///
    /// # Errors
    ///
    /// `Err` if the provided closure returns false.
    pub fn matches_binary_condition<F, U>(self, rhs: U, f: F) -> Assertion
    where
        F: FnOnce(T, U) -> bool,
    {
        self.matches_binary_condition_with_msg(rhs, f, "binary assertion failed")
    }

    /// Make an assertion about this object using a binary operator.
    ///
    /// Before using this method, check that no other method to test your
    /// assertion has been provided.
    ///
    /// # Errors
    ///
    /// `Err` if the provided closure returns false.
    pub fn matches_binary_condition_with_msg<F, U>(
        self,
        rhs: U,
        f: F,
        fail_msg: &'static str,
    ) -> Assertion
    where
        F: FnOnce(T, U) -> bool,
    {
        if f(self.0, rhs) {
            Ok(())
        } else {
            Err(fail_msg)
        }
    }

    /// Assert that `self` is equal to `other`.
    ///
    /// # Errors
    ///
    /// `Err` if the two values are not equal.
    pub fn is_equal_to<U>(self, other: U) -> Assertion
    where
        T: PartialEq<U>,
    {
        binary_condition!(self, other, |lhs, rhs| lhs == rhs)
    }

    /// Assert that `self` is not equal to `other`.
    ///
    /// # Errors
    ///
    /// `Err` if the two values are equal.
    pub fn is_not_equal_to<U>(self, other: U) -> Assertion
    where
        T: PartialEq<U>,
    {
        binary_condition!(self, other, |lhs, rhs| lhs != rhs)
    }
}

impl Assert<bool> {
    /// Assert that `self` is true.
    ///
    /// # Errors
    ///
    /// `Err` if `self` is false.
    pub fn is_true(self) -> Assertion {
        // NOTE: not using the unary_condition macro for this because
        //  "assertion `this` failed" is a terrible error message
        self.matches_unary_condition_with_msg(|this| this, "assertion `this.is_true()` failed")
    }

    /// Assert that `self` is false.
    ///
    /// # Errors
    ///
    /// `Err` if `self` is true.
    pub fn is_false(self) -> Assertion {
        self.matches_unary_condition_with_msg(|this| !this, "assertion `this.is_false()` failed")
    }
}

impl<T> Assert<Option<T>> {
    /// Assert that `self` is `Some`.
    ///
    /// # Errors
    ///
    /// `Err` if `self` is `None`.
    pub fn is_some(self) -> Assertion {
        unary_condition!(self, |opt| opt.is_some())
    }

    /// Assert that `self` is `None`.
    ///
    /// # Errors
    ///
    /// `Err` if `self` is `Some`.
    pub fn is_none(self) -> Assertion {
        unary_condition!(self, |opt| opt.is_none())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn succeed() -> Assertion {
        Assert::succeed()
    }

    #[test]
    fn fail() -> Assertion {
        Assert::fail().should_fail()
    }

    #[test]
    #[should_panic = "called `Result::unwrap()` on an `Err` value: \"assertion was immediate fail\""]
    #[allow(clippy::unwrap_used, reason = "verifies that Assert::fail returns Err")]
    fn fail_sanity_check() {
        Assert::fail().unwrap();
    }

    #[test]
    #[should_panic = "called `Result::unwrap()` on an `Err` value: \"should_fail assertion succeeded\""]
    #[allow(
        clippy::unwrap_used,
        reason = "verifies that should_fail will fail on a success"
    )]
    fn should_fail_should_fail() {
        Assert::succeed().should_fail().unwrap();
    }

    #[test]
    fn shouldnt_fail_shouldnt_fail() -> Assertion {
        Assert::succeed().should_fail().should_fail()
    }

    #[test]
    fn is_equal_to() -> Assertion {
        Assert::that(1 + 2).is_equal_to(3)
    }

    #[test]
    fn isnt_equal_to() -> Assertion {
        Assert::that("fruit").is_equal_to("egg").should_fail()
    }

    #[test]
    fn is_not_equal_to() -> Assertion {
        Assert::that(2 + 3).is_not_equal_to(4000)
    }

    #[test]
    fn isnt_not_equal_to() -> Assertion {
        Assert::that(5_u8.pow(2)).is_not_equal_to(25).should_fail()
    }

    #[test]
    fn is_true() -> Assertion {
        Assert::that(true).is_true()
    }

    #[test]
    fn isnt_true() -> Assertion {
        Assert::that(false).is_true().should_fail()
    }

    #[test]
    fn is_false() -> Assertion {
        Assert::that(false).is_false()
    }

    #[test]
    fn isnt_false() -> Assertion {
        Assert::that(true).is_false().should_fail()
    }

    #[test]
    fn is_some() -> Assertion {
        Assert::that(Some("hi")).is_some()
    }

    #[test]
    fn isnt_some() -> Assertion {
        Assert::that(i8::MIN.checked_abs()).is_some().should_fail()
    }

    #[test]
    fn is_none() -> Assertion {
        Assert::that(3_u8.checked_div(0)).is_none()
    }

    #[test]
    fn isnt_none() -> Assertion {
        Assert::that(Some(42)).is_none().should_fail()
    }
}
