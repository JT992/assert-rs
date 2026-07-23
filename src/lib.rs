#![cfg_attr(feature = "no_std", no_std)]

pub mod assertion;
pub use assertion::Assertion;

use assertion::{BinaryAssertion, UnaryAssertion};

use core::fmt::{Debug, Display};

/// A wrapper around some object that can be reasoned about.
///
/// Use [`Assert::that`] to construct an `Assert` and then use methods to make an [`Assertion`].
/// This can then be returned from the test or processed further (since `Assertion` is just
/// a type alias for Result).
#[derive(Debug, Clone, Copy)]
#[must_use = "this blank assertion will do nothing unless it is tested"]
pub struct Assert<T> {
    this: T,
    info: AssertInfo,
}

#[derive(Debug, Clone, Copy)]
pub struct AssertInfo {
    file: &'static str,
    line: u32,
    column: u32,
}

impl Display for AssertInfo {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self { file, line, column } = *self;
        write!(f, "{file}:{line}:{column}")
    }
}

#[macro_export]
macro_rules! assert_that {
    ($this:expr) => {
        $crate::Assert::manual_constructor(
            $this,
            ::core::file!(),
            ::core::line!(),
            ::core::column!(),
        )
    };
}

impl<T> Assert<T> {
    #[doc(hidden)]
    /// Don't use this constructor. Use [`assert_that!`] instead.
    pub const fn manual_constructor(this: T, file: &'static str, line: u32, column: u32) -> Self {
        Self {
            this,
            info: AssertInfo { file, line, column },
        }
    }

    /// Assert that `self` is equal to `other`.
    ///
    /// # Errors
    ///
    /// `Err` if the two values are not equal.
    pub fn is_equal_to<U>(self, other: U) -> impl Assertion
    where
        T: PartialEq<U> + Debug,
        U: Debug,
    {
        // binary_condition!(self, other, |lhs, rhs| lhs == rhs);
        BinaryAssertion::new(self.this, other, PartialEq::eq, "lhs == rhs", self.info)
    }

    /// Assert that `self` is not equal to `other`.
    ///
    /// # Errors
    ///
    /// `Err` if the two values are equal.
    pub fn is_not_equal_to<U>(self, other: U) -> impl Assertion
    where
        T: PartialEq<U> + Debug,
        U: Debug,
    {
        BinaryAssertion::new(self.this, other, PartialEq::ne, "lhs != rhs", self.info)
    }
}

impl Assert<bool> {
    /// Assert that `self` is true.
    ///
    /// # Errors
    ///
    /// `Err` if `self` is false.
    pub fn is_true(self) -> impl Assertion {
        UnaryAssertion::new(self.this, |x| *x, "this.is_true()", self.info)
    }

    /// Assert that `self` is false.
    ///
    /// # Errors
    ///
    /// `Err` if `self` is true.
    pub fn is_false(self) -> impl Assertion {
        UnaryAssertion::new(self.this, |x| !x, "this.is_false()", self.info)
    }
}

impl<T: Debug> Assert<Option<T>> {
    /// Assert that `self` is `Some`.
    ///
    /// # Errors
    ///
    /// `Err` if `self` is `None`.
    pub fn is_some(self) -> impl Assertion {
        UnaryAssertion::new(self.this, Option::is_some, "this.is_some()", self.info)
    }

    /// Assert that `self` is `None`.
    ///
    /// # Errors
    ///
    /// `Err` if `self` is `Some`.
    pub fn is_none(self) -> impl Assertion {
        UnaryAssertion::new(self.this, Option::is_none, "this.is_none()", self.info)
    }
}

impl<T: Debug, E: Debug> Assert<Result<T, E>> {
    /// Assert that `self` is `Ok`.
    ///
    /// # Errors
    ///
    /// `Err` if `self` is `Err`.
    pub fn is_ok(self) -> impl Assertion {
        UnaryAssertion::new(self.this, Result::is_ok, "this.is_ok()", self.info)
    }

    /// Assert that `self` is `Err`.
    ///
    /// # Errors
    ///
    /// `Err` if `self` is `Ok`.
    pub fn is_err(self) -> impl Assertion {
        UnaryAssertion::new(self.this, Result::is_err, "this.is_err()", self.info)
    }
}

#[cfg(test)]
mod tests;
