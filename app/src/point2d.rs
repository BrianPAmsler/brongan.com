use num::pow::Pow;
use rand::distr::uniform::{SampleBorrow, SampleUniform, Uniform, UniformSampler};
use rand::distr::Distribution;
use rand::Rng;
use std::fmt;
use std::ops::{Add, Div, Mul, Sub};

#[derive(Debug, PartialEq, Default, Clone, Copy)]
pub struct Point2D<T> {
    pub x: T,
    pub y: T,
}

impl<T: Add<T, Output = T>> Add<Point2D<T>> for Point2D<T> {
    type Output = Point2D<T>;

    fn add(self, rhs: Point2D<T>) -> Self::Output {
        Self { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}

impl<T: Sub<T, Output = T>> Sub<Point2D<T>> for Point2D<T> {
    type Output = Point2D<T>;

    fn sub(self, rhs: Point2D<T>) -> Self::Output {
        Self { x: self.x - rhs.x, y: self.y - rhs.y }
    }
}

impl<T: Mul<T, Output = T> + Copy> Mul<T> for Point2D<T> {
    type Output = Point2D<T>;

    fn mul(self, rhs: T) -> Self::Output {
        Self { x: self.x * rhs, y: self.y * rhs }
    }
}

impl<T: Div<T, Output = T> + Copy> Div<T> for Point2D<T> {
    type Output = Point2D<T>;

    fn div(self, rhs: T) -> Self::Output {
        Self { x: self.x / rhs, y: self.y / rhs }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct UniformPoint2D(Uniform<i32>, Uniform<i32>);

impl UniformSampler for UniformPoint2D {
    type X = Point2D<i32>;
    fn new<B1, B2>(low: B1, high: B2) -> Result<Self, rand::distr::uniform::Error>
    where
        B1: SampleBorrow<Self::X> + Sized,
        B2: SampleBorrow<Self::X> + Sized,
    {
        Ok(UniformPoint2D(
            Uniform::new(low.borrow().x, high.borrow().x)?,
            Uniform::new(low.borrow().y, high.borrow().y)?,
        ))
    }

    fn new_inclusive<B1, B2>(low: B1, high: B2) -> Result<Self, rand::distr::uniform::Error>
    where
        B1: SampleBorrow<Self::X> + Sized,
        B2: SampleBorrow<Self::X> + Sized,
    {
        UniformSampler::new(low, high)
    }

    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Self::X {
        Point2D {
            x: self.0.sample(rng),
            y: self.1.sample(rng),
        }
    }
}

impl SampleUniform for Point2D<i32> {
    type Sampler = UniformPoint2D;
}

impl<T> Point2D<T> 
where
    T:  Pow<u8, Output = T>
        + Sub<T, Output = T>
        + Add<T, Output = T>
        + Into<f64>
        + Copy {

    pub fn distance(&self, other: &Point2D<T>) -> f64 {
        Into::into((other.x - self.x).pow(2) + (other.y - self.y).pow(2)).sqrt()
    }

    pub fn magnitude(&self) -> f64 {
       Into::into(self.x.pow(2) + self.y.pow(2)).sqrt()
    }
}

impl<T: std::fmt::Display> fmt::Display for Point2D<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl<T> From<(T, T)> for Point2D<T> {
    fn from(value: (T, T)) -> Self {
        let (x, y) = value;
        Point2D { x, y }
    }
}