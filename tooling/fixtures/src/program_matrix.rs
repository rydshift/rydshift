use std::fmt;
use std::ops::{Add, Index, IndexMut, Mul};

#[derive(Debug, Clone, PartialEq)]
struct Matrix<T> {
    rows: usize,
    columns: usize,
    values: Vec<T>,
}

impl<T> Matrix<T> {
    fn new(rows: usize, columns: usize, values: Vec<T>) -> Self {
        assert_eq!(rows * columns, values.len(), "matrix shape mismatch");
        Self {
            rows,
            columns,
            values,
        }
    }

    fn shape(&self) -> (usize, usize) {
        (self.rows, self.columns)
    }
}

impl<T: Copy> Matrix<T> {
    fn transpose(&self) -> Self {
        let mut values = Vec::with_capacity(self.values.len());
        for column in 0..self.columns {
            for row in 0..self.rows {
                values.push(self[(row, column)]);
            }
        }
        Self::new(self.columns, self.rows, values)
    }

    fn row(&self, row: usize) -> Vec<T> {
        (0..self.columns)
            .map(|column| self[(row, column)])
            .collect()
    }

    fn column(&self, column: usize) -> Vec<T> {
        (0..self.rows).map(|row| self[(row, column)]).collect()
    }

    fn map<U, F>(&self, mut transform: F) -> Matrix<U>
    where
        F: FnMut(T) -> U,
    {
        Matrix::new(
            self.rows,
            self.columns,
            self.values.iter().copied().map(&mut transform).collect(),
        )
    }
}

impl<T> Index<(usize, usize)> for Matrix<T> {
    type Output = T;

    fn index(&self, (row, column): (usize, usize)) -> &Self::Output {
        assert!(
            row < self.rows && column < self.columns,
            "matrix index out of bounds"
        );
        &self.values[row * self.columns + column]
    }
}

impl<T> IndexMut<(usize, usize)> for Matrix<T> {
    fn index_mut(&mut self, (row, column): (usize, usize)) -> &mut Self::Output {
        assert!(
            row < self.rows && column < self.columns,
            "matrix index out of bounds"
        );
        &mut self.values[row * self.columns + column]
    }
}

impl<T> Add for Matrix<T>
where
    T: Copy + Add<Output = T>,
{
    type Output = Self;

    fn add(self, right: Self) -> Self::Output {
        assert_eq!(
            self.shape(),
            right.shape(),
            "matrix addition shape mismatch"
        );
        let values = self
            .values
            .into_iter()
            .zip(right.values)
            .map(|(left, right)| left + right)
            .collect();
        Self::new(self.rows, self.columns, values)
    }
}

impl<T> Mul for Matrix<T>
where
    T: Copy + Add<Output = T> + Mul<Output = T> + Default,
{
    type Output = Self;

    fn mul(self, right: Self) -> Self::Output {
        assert_eq!(
            self.columns, right.rows,
            "matrix multiplication shape mismatch"
        );
        let mut values = Vec::with_capacity(self.rows * right.columns);
        for row in 0..self.rows {
            for column in 0..right.columns {
                let mut total = T::default();
                for offset in 0..self.columns {
                    total = total + self[(row, offset)] * right[(offset, column)];
                }
                values.push(total);
            }
        }
        Self::new(self.rows, right.columns, values)
    }
}

impl<T> Matrix<T>
where
    T: Copy + Default + From<u8>,
{
    fn identity(size: usize) -> Self {
        let mut matrix = Self::new(size, size, vec![T::default(); size * size]);
        for index in 0..size {
            matrix[(index, index)] = T::from(1);
        }
        matrix
    }
}

impl<T: fmt::Display> fmt::Display for Matrix<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..self.rows {
            write!(formatter, "[")?;
            for column in 0..self.columns {
                if column > 0 {
                    write!(formatter, ", ")?;
                }
                write!(formatter, "{}", self[(row, column)])?;
            }
            write!(formatter, "]")?;
            if row + 1 < self.rows {
                writeln!(formatter)?;
            }
        }
        Ok(())
    }
}

fn trace<T>(matrix: &Matrix<T>) -> T
where
    T: Copy + Add<Output = T> + Mul<Output = T> + Default,
{
    assert_eq!(
        matrix.rows, matrix.columns,
        "trace requires a square matrix"
    );
    (0..matrix.rows).fold(T::default(), |total, index| total + matrix[(index, index)])
}

fn row_sums<T>(matrix: &Matrix<T>) -> Vec<T>
where
    T: Copy + Add<Output = T> + Mul<Output = T> + Default,
{
    (0..matrix.rows)
        .map(|row| {
            matrix
                .row(row)
                .into_iter()
                .fold(T::default(), |total, value| total + value)
        })
        .collect()
}

fn dot<T>(left: &[T], right: &[T]) -> T
where
    T: Copy + Add<Output = T> + Mul<Output = T> + Default,
{
    assert_eq!(left.len(), right.len(), "dot product shape mismatch");
    left.iter()
        .copied()
        .zip(right.iter().copied())
        .fold(T::default(), |total, (left, right)| total + left * right)
}

pub fn main() {
    let left = Matrix::new(2, 3, vec![1_i64, 2, 3, 4, 5, 6]);
    let right = Matrix::new(3, 2, vec![7_i64, 8, 9, 10, 11, 12]);
    let product = left.clone() * right;
    println!("left {}x{}\n{}", left.rows, left.columns, left);
    println!("transpose\n{}", left.transpose());
    println!("product\n{}", product);
    println!("trace {}", trace(&product));
    println!("row sums {:?}", row_sums(&product));
    println!("dot {}", dot(&left.row(0), &left.row(1)));
    println!("second column {:?}", left.column(1));

    let identity = Matrix::<i64>::identity(2);
    println!("identity\n{}", identity);
    println!("product * identity\n{}", product.clone() * identity.clone());
    println!("product + identity\n{}", product + identity);

    let floats = Matrix::new(2, 2, vec![1.5_f64, 2.0, -0.5, 4.0]);
    let scale = Matrix::new(2, 2, vec![2.0_f64, 0.0, 0.0, 0.5]);
    let transformed = floats.clone() * scale;
    println!("floats\n{floats}");
    println!("transformed\n{transformed}");
    println!("float trace {:.2}", trace(&transformed));
    println!("rounded\n{}", transformed.map(f64::round));

    let mut edited = Matrix::<f64>::identity(3);
    edited[(0, 2)] = 2.5;
    edited[(2, 0)] = -1.25;
    println!("edited {:?}\n{}", edited.shape(), edited);
}

pub fn panic_case_shape_mismatch() {
    let left = Matrix::new(1, 2, vec![1_i64, 2]);
    let right = Matrix::new(1, 2, vec![3_i64, 4]);
    let _ = left * right;
}
