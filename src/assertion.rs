use core::fmt::{Debug, Display};

use crate::AssertInfo;

#[cfg(not(feature = "no_std"))]
#[must_use = "assertions do not fire unless returned from a test"]
/// An assertion that has been made about some object.
pub trait Assertion: Debug + Display + std::process::Termination {
    fn test(&self) -> bool;

    fn should_fail(self) -> ShouldFail<Self>
    where
        Self: Sized,
    {
        ShouldFail(self)
    }

    #[allow(
        clippy::panic,
        reason = "I agree with you clippy, but some people don't care about panics."
    )]
    fn unwrap(&self) {
        assert!(self.test(), "failed assertion was unwrapped:\n{self}");
    }
}

#[cfg(feature = "no_std")]
#[must_use = "assertions do not fire unless returned from a test"]
/// An assertion that has been made about some object.
pub trait Assertion: Debug + Display {
    fn test(&self) -> bool;

    fn should_fail(self) -> ShouldFail<Self>
    where
        Self: Sized,
    {
        ShouldFail(self)
    }
}

#[must_use = "assertions do not fire unless returned from a test"]
pub struct BinaryAssertion<F, T, U>
where
    F: Fn(&T, &U) -> bool,
{
    lhs: T,
    rhs: U,
    test_function: F,
    test_repr: &'static str,
    info: AssertInfo,
}

impl<F, T, U> Display for BinaryAssertion<F, T, U>
where
    F: Fn(&T, &U) -> bool,
    T: Debug,
    U: Debug,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            lhs,
            rhs,
            test_function: _,
            test_repr,
            info: AssertInfo { file, line, column },
        } = self;

        write!(
            f,
            "assertion starting at {file}:{line}:{column} failed: `{test_repr}`\n lhs: {lhs:?}\n rhs: {rhs:?}"
        )
    }
}

impl<F, T, U> Debug for BinaryAssertion<F, T, U>
where
    F: Fn(&T, &U) -> bool,
    T: Debug,
    U: Debug,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        Display::fmt(self, f)
    }
}

impl<F, T, U> BinaryAssertion<F, T, U>
where
    F: Fn(&T, &U) -> bool,
{
    pub(crate) const fn new(
        lhs: T,
        rhs: U,
        test_function: F,
        test_repr: &'static str,
        info: AssertInfo,
    ) -> Self {
        Self {
            lhs,
            rhs,
            test_function,
            test_repr,
            info,
        }
    }
}

#[cfg(not(feature = "no_std"))]
impl<F, T, U> std::process::Termination for BinaryAssertion<F, T, U>
where
    F: Fn(&T, &U) -> bool,
    T: Debug,
    U: Debug,
{
    fn report(self) -> std::process::ExitCode {
        if self.test() {
            std::process::ExitCode::SUCCESS
        } else {
            println!("{self}");
            std::process::ExitCode::FAILURE
        }
    }
}

impl<F, T, U> Assertion for BinaryAssertion<F, T, U>
where
    F: Fn(&T, &U) -> bool,
    T: Debug,
    U: Debug,
{
    fn test(&self) -> bool {
        (self.test_function)(&self.lhs, &self.rhs)
    }
}

#[must_use = "assertions do not fire unless returned from a test"]
pub struct UnaryAssertion<F, T>
where
    F: Fn(&T) -> bool,
{
    this: T,
    test_function: F,
    test_repr: &'static str,
    info: AssertInfo,
}

impl<F, T> Display for UnaryAssertion<F, T>
where
    F: Fn(&T) -> bool,
    T: Debug,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            this,
            test_function: _,
            test_repr,
            info: AssertInfo { file, line, column },
        } = self;

        write!(
            f,
            "assertion starting at {file}:{line}:{column} failed: `{test_repr}`\nthis: {this:?}"
        )
    }
}

impl<F, T> Debug for UnaryAssertion<F, T>
where
    F: Fn(&T) -> bool,
    T: Debug,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        Display::fmt(self, f)
    }
}

impl<F, T> UnaryAssertion<F, T>
where
    F: Fn(&T) -> bool,
{
    pub(crate) const fn new(
        this: T,
        test_function: F,
        test_repr: &'static str,
        info: AssertInfo,
    ) -> Self {
        Self {
            this,
            test_function,
            test_repr,
            info,
        }
    }
}

#[cfg(not(feature = "no_std"))]
impl<F, T> std::process::Termination for UnaryAssertion<F, T>
where
    F: Fn(&T) -> bool,
    T: Debug,
{
    fn report(self) -> std::process::ExitCode {
        if self.test() {
            std::process::ExitCode::SUCCESS
        } else {
            println!("{self}");
            std::process::ExitCode::FAILURE
        }
    }
}

impl<F, T> Assertion for UnaryAssertion<F, T>
where
    F: Fn(&T) -> bool,
    T: Debug,
{
    fn test(&self) -> bool {
        (self.test_function)(&self.this)
    }
}

#[must_use = "assertions do not fire unless returned from a test"]
pub struct Succeed {
    info: AssertInfo,
}

impl Display for Succeed {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let AssertInfo { file, line, column } = self.info;

        write!(
            f,
            "assertion starting at {file}:{line}:{column} was forced success"
        )
    }
}

impl Debug for Succeed {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        Display::fmt(self, f)
    }
}

impl Succeed {
    #[doc(hidden)]
    /// Don't use this constructor. Use [`succeed!`] instead.
    pub const fn manual_constructor(file: &'static str, line: u32, column: u32) -> Self {
        Self {
            info: AssertInfo { file, line, column },
        }
    }
}

#[cfg(not(feature = "no_std"))]
impl std::process::Termination for Succeed {
    fn report(self) -> std::process::ExitCode {
        std::process::ExitCode::SUCCESS
    }
}

impl Assertion for Succeed {
    fn test(&self) -> bool {
        true
    }
}

#[macro_export]
macro_rules! succeed {
    () => {
        $crate::assertion::Succeed::manual_constructor(
            ::core::file!(),
            ::core::line!(),
            ::core::column!(),
        )
    };
}

#[must_use = "assertions do not fire unless returned from a test"]
pub struct Fail {
    info: AssertInfo,
}

impl Display for Fail {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let AssertInfo { file, line, column } = self.info;

        write!(
            f,
            "assertion starting at {file}:{line}:{column} was forced fail"
        )
    }
}

impl Debug for Fail {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        Display::fmt(self, f)
    }
}

impl Fail {
    #[doc(hidden)]
    /// Don't use this constructor. Use [`fail!`] instead.
    pub const fn manual_constructor(file: &'static str, line: u32, column: u32) -> Self {
        Self {
            info: AssertInfo { file, line, column },
        }
    }
}

#[cfg(not(feature = "no_std"))]
impl std::process::Termination for Fail {
    fn report(self) -> std::process::ExitCode {
        std::process::ExitCode::FAILURE
    }
}

impl Assertion for Fail {
    fn test(&self) -> bool {
        false
    }
}

#[macro_export]
macro_rules! fail {
    () => {
        $crate::assertion::Fail::manual_constructor(
            ::core::file!(),
            ::core::line!(),
            ::core::column!(),
        )
    };
}

pub struct ShouldFail<A: Assertion>(A);

impl<A: Assertion> Display for ShouldFail<A> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let inner = &self.0;
        write!(f, "assertion expected to fail succeeded:\n{inner}")
    }
}

#[cfg(not(feature = "no_std"))]
impl<A: Assertion> std::process::Termination for ShouldFail<A> {
    fn report(self) -> std::process::ExitCode {
        if self.0.test() {
            println!("{self}");
            std::process::ExitCode::FAILURE
        } else {
            std::process::ExitCode::SUCCESS
        }
    }
}

impl<A: Assertion> Assertion for ShouldFail<A> {
    fn test(&self) -> bool {
        !self.0.test()
    }
}

impl<A: Assertion> Debug for ShouldFail<A> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        Display::fmt(self, f)
    }
}
