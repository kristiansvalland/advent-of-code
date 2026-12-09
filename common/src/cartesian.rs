//! Module containing cartesian coordinate functionality.

use std::{
    fmt::Display,
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign},
};

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub struct Vector2D<T>(T, T);

impl<T> Vector2D<T> {
    /// Construct a new vector2D from an x and y coordinate.
    pub fn new(x: T, y: T) -> Self {
        Self(x, y)
    }

    /// Converts each component to `U`, failing if either conversion fails.
    pub fn try_cast<U: TryFrom<T>>(self) -> Result<Vector2D<U>, U::Error> {
        Ok(Vector2D(U::try_from(self.0)?, U::try_from(self.1)?))
    }
    pub fn map<U>(self, f: impl Fn(T) -> U) -> Vector2D<U> {
        Vector2D(f(self.0), f(self.1))
    }
}

impl<T: Display> Display for Vector2D<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Vector2D[{0}, {1}]", self.0, self.1)
    }
}

impl<T: AddAssign> AddAssign for Vector2D<T> {
    fn add_assign(&mut self, rhs: Vector2D<T>) {
        self.0 += rhs.0;
        self.1 += rhs.1;
    }
}

impl<T: AddAssign> Add for Vector2D<T> {
    type Output = Self;
    fn add(mut self, rhs: Vector2D<T>) -> Self {
        self += rhs;
        self
    }
}

impl<T: SubAssign> SubAssign<Vector2D<T>> for Vector2D<T> {
    fn sub_assign(&mut self, rhs: Vector2D<T>) {
        self.0 -= rhs.0;
        self.1 -= rhs.1;
    }
}

impl<T: SubAssign> Sub for Vector2D<T> {
    type Output = Self;
    fn sub(mut self, rhs: Self) -> Self::Output {
        self -= rhs;
        self
    }
}

impl<T: MulAssign + Copy> MulAssign<T> for Vector2D<T> {
    fn mul_assign(&mut self, rhs: T) {
        self.0 *= rhs;
        self.1 *= rhs;
    }
}

impl<T: MulAssign + Copy> Mul<T> for Vector2D<T> {
    type Output = Vector2D<T>;
    fn mul(mut self, rhs: T) -> Self::Output {
        self *= rhs;
        self
    }
}

impl<T: DivAssign + Copy> DivAssign<T> for Vector2D<T> {
    fn div_assign(&mut self, rhs: T) {
        self.0 /= rhs;
        self.1 /= rhs;
    }
}

impl<T: DivAssign + Copy> Div<T> for Vector2D<T> {
    type Output = Vector2D<T>;
    fn div(mut self, rhs: T) -> Self::Output {
        self /= rhs;
        self
    }
}
