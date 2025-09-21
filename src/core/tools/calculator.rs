use anyhow::Result;
use async_trait::async_trait;
use serde_json::{json, Value};
use super::base::Tool;

pub struct CalculatorTool;

impl CalculatorTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for CalculatorTool {
    fn name(&self) -> &str {
        "calculator"
    }

    fn description(&self) -> &str {
        "Perform mathematical calculations"
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "expression": {
                    "type": "string",
                    "description": "Mathematical expression to evaluate"
                }
            },
            "required": ["expression"]
        })
    }

    async fn execute(&self, args: Value) -> Result<String> {
        let expression = args.get("expression")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Expression is required"))?;

        // Simple calculator implementation for basic operations
        let result = self.evaluate_expression(expression)?;

        // Format the result nicely
        if result.fract() == 0.0 {
            Ok(format!("{} = {}", expression, result as i64))
        } else {
            Ok(format!("{} = {}", expression, result))
        }
    }
}

impl CalculatorTool {
    fn evaluate_expression(&self, expr: &str) -> Result<f64> {
        // Remove spaces and validate characters
        let cleaned = expr.replace(" ", "");

        // Basic validation - only allow numbers, operators, parentheses
        for c in cleaned.chars() {
            if !c.is_ascii_digit() && !"+-*/().".contains(c) {
                return Err(anyhow::anyhow!("Invalid character in expression: {}", c));
            }
        }

        // Simple evaluation for basic arithmetic
        self.eval_basic(&cleaned)
    }

    fn eval_basic(&self, expr: &str) -> Result<f64> {
        // Handle parentheses first
        if expr.contains('(') {
            return self.eval_with_parentheses(expr);
        }

        // Parse multiplication and division first
        if let Some(pos) = expr.rfind('*') {
            let left = self.eval_basic(&expr[..pos])?;
            let right = self.eval_basic(&expr[pos + 1..])?;
            return Ok(left * right);
        }

        if let Some(pos) = expr.rfind('/') {
            let left = self.eval_basic(&expr[..pos])?;
            let right = self.eval_basic(&expr[pos + 1..])?;
            if right == 0.0 {
                return Err(anyhow::anyhow!("Division by zero"));
            }
            return Ok(left / right);
        }

        // Then handle addition and subtraction
        if let Some(pos) = expr.rfind('+') {
            let left = self.eval_basic(&expr[..pos])?;
            let right = self.eval_basic(&expr[pos + 1..])?;
            return Ok(left + right);
        }

        if let Some(pos) = expr.rfind('-') {
            if pos > 0 { // Make sure it's not a negative number at the start
                let left = self.eval_basic(&expr[..pos])?;
                let right = self.eval_basic(&expr[pos + 1..])?;
                return Ok(left - right);
            }
        }

        // Parse as number
        expr.parse::<f64>()
            .map_err(|_| anyhow::anyhow!("Invalid number: {}", expr))
    }

    fn eval_with_parentheses(&self, expr: &str) -> Result<f64> {
        let mut result = expr.to_string();

        while result.contains('(') {
            // Find innermost parentheses
            let mut start = 0;
            let mut depth = 0;
            let mut inner_start = 0;
            let mut inner_end = 0;

            for (i, c) in result.chars().enumerate() {
                match c {
                    '(' => {
                        if depth == 0 {
                            inner_start = i;
                        }
                        depth += 1;
                    }
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            inner_end = i;
                            break;
                        }
                    }
                    _ => {}
                }
            }

            if depth != 0 {
                return Err(anyhow::anyhow!("Mismatched parentheses"));
            }

            let inner_expr = &result[inner_start + 1..inner_end];
            let inner_result = self.eval_basic(inner_expr)?;

            result.replace_range(inner_start..=inner_end, &inner_result.to_string());
        }

        self.eval_basic(&result)
    }
}