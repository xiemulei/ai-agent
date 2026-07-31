use serde::Deserialize;

pub fn calculator(
    operator: &str,
    first_number: f64,
    second_number: f64,
) -> anyhow::Result<f64, String> {
    match operator {
        "add" => Ok(first_number + second_number),
        "sub" => Ok(first_number - second_number),
        "mul" => Ok(first_number * second_number),
        "div" => {
            if second_number == 0.0 {
                Err("Cannot divide by zero".into())
            } else {
                Ok(first_number / second_number)
            }
        }
        other => Err(format!("Unknown operator: {}", other)),
    }
}

#[derive(Deserialize, Debug)]
pub struct CalculatorArgs {
    pub operator: String,
    pub first_number: f64,
    pub second_number: f64,
}
