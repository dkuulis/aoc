use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use num_rational::BigRational;
use num_traits::{ToPrimitive, Zero};
use std::collections::BTreeMap;

const DAY: &str = "07";
const SAMPLE_FILE: &str = concatcp!("samples/", DAY, ".txt");
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn parse(lines: &[String]) -> Result<Vec<Equation<'_>>> {
    let mut result = Vec::new();

    for (i, line) in lines.iter().enumerate() {
        let (id, definition) = line
            .split_once(" is ")
            .with_context(|| format!("expected '<id> is <def> on line {}", i + 1))?;

        let mut equation = Equation::default();
        if let Some(pair) = definition.strip_prefix("at ") {
            let (x, y) = pair.split_once(",").unwrap();

            // "A is at x,y" -> A = (x, y).
            equation.add(id, rational(1));
            equation.rhs = [rational(x.parse()?), rational(y.parse()?)];
        } else if let Some(parts) = definition.strip_prefix("between ") {
            let (a, b) = parts.split_once(" and ").unwrap();

            // "A is between B and C" -> A = (B + C) / 2
            // -> 2A - B - C = (0, 0).
            equation.add(id, rational(2));
            equation.add(a, rational(-1));
            equation.add(b, rational(-1));
        } else {
            let (point, from) = definition.split_once(" from ").unwrap();
            let (x, y) = point.split_once(",").unwrap();

            // "A is dx,dy from B" -> A = B + (dx, dy)
            // -> A - B = (dx, dy).
            equation.add(id, rational(1));
            equation.add(from, rational(-1));
            equation.rhs = [rational(x.parse()?), rational(y.parse()?)];
        }

        result.push(equation);
    }

    Ok(result)
}

// Each row represents sum(coefficients[id] * id) = rhs for both axes.
#[derive(Clone, Default)]
struct Equation<'a> {
    // Sorted variables let elimination cancel pivots in a consistent order.
    coefficients: BTreeMap<&'a str, BigRational>,
    rhs: [BigRational; 2],
}

impl<'a> Equation<'a> {
    fn add(&mut self, id: &'a str, coefficient: BigRational) {
        let value = self.coefficients.entry(id).or_default();
        *value += coefficient;
        if value.is_zero() {
            self.coefficients.remove(id);
        }
    }

    fn subtract(&mut self, other: &Self, factor: BigRational) {
        // Row operation: self = self - factor * other. Apply it to both sides
        // of the equation, using the same coefficients for the x and y axes.
        for (&id, coefficient) in &other.coefficients {
            self.add(id, -(coefficient * &factor));
        }
        for (value, other_value) in self.rhs.iter_mut().zip(&other.rhs) {
            *value -= other_value * &factor;
        }
    }
}

fn rational(value: i32) -> BigRational {
    BigRational::from_integer(value.into())
}

fn solve(equations: &[Equation<'_>], what: &str) -> Result<(i32, i32)> {
    // Gaussian elimination with sparse rows. A pivot is a row's first variable
    // in alphabetical order, with coefficient 1. Its row can still contain
    // later variables; it need not give the pivot's coordinates directly.
    let mut pivots: BTreeMap<&str, Equation<'_>> = BTreeMap::new();

    for (i, equation) in equations.iter().enumerate() {
        let mut row = equation.clone();

        // Reduce this equation using the independent equations stored so far.
        loop {
            let Some((&pivot, coefficient)) = row.coefficients.first_key_value() else {
                // All variables canceled: 0 = (0, 0) is redundant, while any
                // nonzero RHS contradicts the equations already processed.
                ensure!(
                    row.rhs.iter().all(Zero::is_zero),
                    "inconsistent constraints at equation {}",
                    i + 1
                );
                break;
            };
            let coefficient = coefficient.clone();
            if let Some(existing) = pivots.get(pivot) {
                // The stored row has coefficient 1 for this variable. Subtract
                // coefficient * stored_row to cancel it from the current row.
                // For example: (2A + B) - 2 * (A - C) = B + 2C.
                // Neither row contains variables before this pivot, so each
                // cancellation moves us forward in alphabetical order.
                row.subtract(existing, coefficient);
            } else {
                // This leading variable has no stored pivot yet, so the row
                // adds an independent constraint. Divide the entire equation
                // by its leading coefficient: 2B + C = d -> B + C/2 = d/2.
                // Exact fractions preserve these divisions without rounding.
                for value in row.coefficients.values_mut().chain(row.rhs.iter_mut()) {
                    *value /= &coefficient;
                }
                pivots.insert(pivot, row);
                break;
            }
        }
    }

    // Reduce the requested variable itself. Free variables elsewhere are allowed;
    // only this expression must become independent of all of them.
    let mut target = Equation::default();
    target.add(what, rational(1));
    
    // Visit pivots in alphabetical order. Eliminating one may introduce later
    // variables, which subsequent pivot rows can then eliminate in turn.
    for (&pivot, row) in &pivots {
        if let Some(coefficient) = target.coefficients.get(pivot).cloned() {
            target.subtract(row, coefficient);
        }
    }
    // Any remaining coefficient means the answer depends on a free variable.
    ensure!(
        target.coefficients.is_empty(),
        "{what} is not uniquely determined"
    );

    // The target starts as X = 0. Subtracting equations that express X's value
    // cancels X and leaves its negative on the RHS, so negate to get the answer.
    let integer = |value: &BigRational| -> Result<i32> {
        ensure!(
            value.is_integer(),
            "{what} has a non-integer coordinate: {}",
            -value
        );
        (-value.to_integer())
            .to_i32()
            .with_context(|| format!("{what} coordinate is outside i32 range"))
    };
    Ok((integer(&target.rhs[0])?, integer(&target.rhs[1])?))
}

fn main() -> Result<()> {
    start_day(DAY);

    let sample = read_lines(SAMPLE_FILE)?;
    let sample = parse(&sample)?;

    let input = read_lines(INPUT_FILE)?;
    let input = parse(&input)?;

    //region Part 1
    println!("=== Part 1 ===");

    let actual = solve(&sample, "SHOVEL")?;
    assert_eq!((10185, 13797), actual, "sample");

    let (x, y) = time_snippet!(solve(&input, "SHOVEL")?);
    println!("Result = {x},{y}");
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    let (x, y) = time_snippet!(solve(&input, "X")?);
    println!("Result = {x},{y}");
    //endregion

    Ok(())
}
