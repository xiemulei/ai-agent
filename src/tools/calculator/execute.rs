use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, Debug, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Deserialize, Debug, JsonSchema)]
pub struct CalculatorArgs {
    pub operator: Operator,
    pub first_number: f64,
    pub second_number: f64,
}

pub fn calculator(
    operator: &Operator,
    first_number: f64,
    second_number: f64,
) -> anyhow::Result<f64, String> {
    match operator {
        Operator::Add => Ok(first_number + second_number),
        Operator::Subtract => Ok(first_number - second_number),
        Operator::Multiply => Ok(first_number * second_number),
        Operator::Divide => {
            if second_number == 0.0 {
                Err("Cannot divide by zero".into())
            } else {
                Ok(first_number / second_number)
            }
        }
    }
}
