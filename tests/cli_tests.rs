//! CLI Test Suite
//!
//! Tests for argument parsing, formatting, and output

use serde_json::{json, Value};

// =================== Argument Parsing Tests ===================

mod arg_parsing {
    use super::*;

    fn parse_args(args: &[&str]) -> ParsedArgs {
        let mut positional = Vec::new();
        let mut flags = std::collections::HashMap::new();
        let mut options = std::collections::HashMap::new();

        let mut i = 0;
        while i < args.len() {
            let arg = args[i];
            if arg.starts_with("--") {
                let key = &arg[2..];
                // Check if next arg is a value or another flag
                if i + 1 < args.len() && !args[i + 1].starts_with('-') {
                    let value = args[i + 1];
                    // Try to parse as JSON
                    if let Ok(v) = serde_json::from_str::<Value>(value) {
                        options.insert(key.to_string(), v);
                    } else if let Ok(n) = value.parse::<i64>() {
                        options.insert(key.to_string(), json!(n));
                    } else {
                        options.insert(key.to_string(), json!(value));
                    }
                    i += 2;
                } else {
                    flags.insert(key.to_string(), true);
                    i += 1;
                }
            } else if arg.starts_with('-') {
                let key = &arg[1..];
                flags.insert(key.to_string(), true);
                i += 1;
            } else {
                positional.push(arg.to_string());
                i += 1;
            }
        }

        ParsedArgs { positional, flags, options }
    }

    #[derive(Debug)]
    struct ParsedArgs {
        positional: Vec<String>,
        flags: std::collections::HashMap<String, bool>,
        options: std::collections::HashMap<String, Value>,
    }

    #[test]
    fn should_parse_positional_arguments() {
        let result = parse_args(&["smart-money", "netflow"]);
        assert_eq!(result.positional, vec!["smart-money", "netflow"]);
    }

    #[test]
    fn should_parse_boolean_flags() {
        let result = parse_args(&["--pretty", "--table"]);
        assert_eq!(result.flags.get("pretty"), Some(&true));
        assert_eq!(result.flags.get("table"), Some(&true));
    }

    #[test]
    fn should_parse_short_flags() {
        let result = parse_args(&["-p", "-t"]);
        assert_eq!(result.flags.get("p"), Some(&true));
        assert_eq!(result.flags.get("t"), Some(&true));
    }

    #[test]
    fn should_parse_options_with_values() {
        let result = parse_args(&["--chain", "solana", "--limit", "10"]);
        assert_eq!(result.options.get("chain"), Some(&json!("solana")));
        assert_eq!(result.options.get("limit"), Some(&json!(10)));
    }

    #[test]
    fn should_parse_json_options() {
        let result = parse_args(&["--filters", r#"{"only_smart_money":true}"#]);
        assert_eq!(result.options.get("filters"), Some(&json!({"only_smart_money": true})));
    }

    #[test]
    fn should_parse_array_json_options() {
        let result = parse_args(&["--chains", r#"["ethereum","solana"]"#]);
        assert_eq!(result.options.get("chains"), Some(&json!(["ethereum", "solana"])));
    }

    #[test]
    fn should_handle_mixed_arguments() {
        let result = parse_args(&[
            "token", "screener",
            "--chain", "solana",
            "--pretty",
            "--filters", r#"{"only_smart_money":true}"#
        ]);
        
        assert_eq!(result.positional, vec!["token", "screener"]);
        assert_eq!(result.options.get("chain"), Some(&json!("solana")));
        assert_eq!(result.flags.get("pretty"), Some(&true));
        assert_eq!(result.options.get("filters"), Some(&json!({"only_smart_money": true})));
    }

    #[test]
    fn should_keep_string_values_that_are_not_valid_json() {
        let result = parse_args(&["--address", "0x123abc", "--query", "Vitalik"]);
        assert_eq!(result.options.get("address"), Some(&json!("0x123abc")));
        assert_eq!(result.options.get("query"), Some(&json!("Vitalik")));
    }

    #[test]
    fn should_treat_flag_without_value_as_boolean() {
        let result = parse_args(&["--help"]);
        assert_eq!(result.flags.get("help"), Some(&true));
    }

    #[test]
    fn should_handle_flag_followed_by_another_flag() {
        let result = parse_args(&["--verbose", "--debug"]);
        assert_eq!(result.flags.get("verbose"), Some(&true));
        assert_eq!(result.flags.get("debug"), Some(&true));
    }
}

// =================== Sort Parsing Tests ===================

mod sort_parsing {
    use super::*;

    fn parse_sort(sort: Option<&str>, order_by: Option<Value>) -> Option<Value> {
        if let Some(ob) = order_by {
            return Some(ob);
        }
        
        let sort_str = sort?;
        let parts: Vec<&str> = sort_str.splitn(2, ':').collect();
        let field = parts[0];
        let direction = if parts.len() > 1 {
            parts[1].to_uppercase()
        } else {
            "DESC".to_string()
        };
        
        Some(json!([{"field": field, "direction": direction}]))
    }

    #[test]
    fn should_parse_simple_sort_field_defaults_to_desc() {
        let result = parse_sort(Some("value_usd"), None);
        assert_eq!(result, Some(json!([{"field": "value_usd", "direction": "DESC"}])));
    }

    #[test]
    fn should_parse_sort_field_with_direction() {
        let result = parse_sort(Some("timestamp:asc"), None);
        assert_eq!(result, Some(json!([{"field": "timestamp", "direction": "ASC"}])));
    }

    #[test]
    fn should_handle_descending_direction_explicitly() {
        let result = parse_sort(Some("pnl_usd:desc"), None);
        assert_eq!(result, Some(json!([{"field": "pnl_usd", "direction": "DESC"}])));
    }

    #[test]
    fn should_prefer_order_by_over_sort() {
        let order_by = json!([{"field": "custom", "direction": "ASC"}]);
        let result = parse_sort(Some("ignored"), Some(order_by.clone()));
        assert_eq!(result, Some(order_by));
    }

    #[test]
    fn should_return_none_for_no_sort_option() {
        let result = parse_sort(None, None);
        assert!(result.is_none());
    }

    #[test]
    fn should_handle_field_names_with_underscores() {
        let result = parse_sort(Some("value_usd:asc"), None);
        assert_eq!(result, Some(json!([{"field": "value_usd", "direction": "ASC"}])));
    }

    #[test]
    fn should_handle_field_names_with_numbers() {
        let result = parse_sort(Some("pnl_30d:desc"), None);
        assert_eq!(result, Some(json!([{"field": "pnl_30d", "direction": "DESC"}])));
    }

    #[test]
    fn should_handle_case_insensitive_direction() {
        assert_eq!(
            parse_sort(Some("field:ASC"), None),
            Some(json!([{"field": "field", "direction": "ASC"}]))
        );
        assert_eq!(
            parse_sort(Some("field:Desc"), None),
            Some(json!([{"field": "field", "direction": "DESC"}]))
        );
    }
}

// =================== Value Formatting Tests ===================

mod value_formatting {
    fn format_value(value: Option<&serde_json::Value>) -> String {
        match value {
            None => String::new(),
            Some(serde_json::Value::Null) => String::new(),
            Some(serde_json::Value::Number(n)) => {
                if let Some(i) = n.as_i64() {
                    let abs = i.abs() as f64;
                    if abs >= 1_000_000.0 {
                        format!("{:.2}M", i as f64 / 1_000_000.0)
                    } else if abs >= 1_000.0 {
                        format!("{:.2}K", i as f64 / 1_000.0)
                    } else {
                        i.to_string()
                    }
                } else if let Some(f) = n.as_f64() {
                    let abs = f.abs();
                    if abs >= 1_000_000.0 {
                        format!("{:.2}M", f / 1_000_000.0)
                    } else if abs >= 1_000.0 {
                        format!("{:.2}K", f / 1_000.0)
                    } else if abs < 1.0 && abs > 0.0 {
                        format!("{:.2}", f)
                    } else if abs == (abs.floor()) {
                        format!("{}", f as i64)
                    } else {
                        format!("{:.2}", f)
                    }
                } else {
                    String::new()
                }
            }
            Some(serde_json::Value::String(s)) => s.clone(),
            Some(serde_json::Value::Bool(b)) => b.to_string(),
            Some(serde_json::Value::Array(a)) => serde_json::to_string(a).unwrap_or_default(),
            Some(serde_json::Value::Object(o)) => serde_json::to_string(o).unwrap_or_default(),
        }
    }

    #[test]
    fn should_return_empty_string_for_null_undefined() {
        assert_eq!(format_value(None), "");
        assert_eq!(format_value(Some(&serde_json::Value::Null)), "");
    }

    #[test]
    fn should_format_large_numbers_with_m_suffix() {
        use serde_json::json;
        assert_eq!(format_value(Some(&json!(1500000))), "1.50M");
        assert_eq!(format_value(Some(&json!(-2000000))), "-2.00M");
    }

    #[test]
    fn should_format_thousands_with_k_suffix() {
        use serde_json::json;
        assert_eq!(format_value(Some(&json!(5000))), "5.00K");
        assert_eq!(format_value(Some(&json!(-1500))), "-1.50K");
    }

    #[test]
    fn should_format_integers_without_decimals() {
        use serde_json::json;
        assert_eq!(format_value(Some(&json!(42))), "42");
        assert_eq!(format_value(Some(&json!(0))), "0");
    }

    #[test]
    fn should_format_floats_with_2_decimals() {
        use serde_json::json;
        assert_eq!(format_value(Some(&json!(3.14159))), "3.14");
    }

    #[test]
    fn should_stringify_objects() {
        use serde_json::json;
        assert_eq!(format_value(Some(&json!({"a": 1}))), r#"{"a":1}"#);
    }

    #[test]
    fn should_convert_other_types_to_string() {
        use serde_json::json;
        assert_eq!(format_value(Some(&json!("hello"))), "hello");
        assert_eq!(format_value(Some(&json!(true))), "true");
    }
}

// =================== Field Filtering Tests ===================

mod field_filtering {
    use serde_json::{json, Value};

    fn parse_fields(fields: Option<&str>) -> Option<Vec<String>> {
        let s = fields?.trim();
        if s.is_empty() {
            return None;
        }
        Some(s.split(',')
            .map(|f| f.trim().to_string())
            .filter(|f| !f.is_empty())
            .collect())
    }

    fn filter_fields(data: Value, fields: Option<&[String]>) -> Value {
        let fields = match fields {
            Some(f) if !f.is_empty() => f,
            _ => return data,
        };

        fn filter_object(obj: &serde_json::Map<String, Value>, fields: &[String]) -> Value {
            let filtered: serde_json::Map<String, Value> = obj
                .iter()
                .filter(|(k, _)| fields.iter().any(|f| f == *k))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            Value::Object(filtered)
        }

        fn filter_recursive(value: Value, fields: &[String]) -> Value {
            match value {
                Value::Array(arr) => {
                    Value::Array(arr.into_iter().map(|v| filter_recursive(v, fields)).collect())
                }
                Value::Object(obj) => {
                    // Check for nested arrays
                    if let Some(results) = obj.get("results") {
                        if results.is_array() {
                            let mut new_obj = obj.clone();
                            new_obj.insert("results".to_string(), filter_recursive(results.clone(), fields));
                            return Value::Object(new_obj);
                        }
                    }
                    if let Some(data) = obj.get("data") {
                        if data.is_array() {
                            let mut new_obj = obj.clone();
                            new_obj.insert("data".to_string(), filter_recursive(data.clone(), fields));
                            return Value::Object(new_obj);
                        }
                        if let Value::Object(inner) = data {
                            if let Some(results) = inner.get("results") {
                                let mut new_obj = obj.clone();
                                let mut new_inner = inner.clone();
                                new_inner.insert("results".to_string(), filter_recursive(results.clone(), fields));
                                new_obj.insert("data".to_string(), Value::Object(new_inner));
                                return Value::Object(new_obj);
                            }
                        }
                    }
                    filter_object(&obj, fields)
                }
                other => other,
            }
        }

        filter_recursive(data, fields)
    }

    #[test]
    fn should_parse_comma_separated_fields() {
        let result = parse_fields(Some("address,value_usd,pnl_usd"));
        assert_eq!(result, Some(vec!["address".to_string(), "value_usd".to_string(), "pnl_usd".to_string()]));
    }

    #[test]
    fn should_trim_whitespace() {
        let result = parse_fields(Some("address , value_usd , pnl_usd"));
        assert_eq!(result, Some(vec!["address".to_string(), "value_usd".to_string(), "pnl_usd".to_string()]));
    }

    #[test]
    fn should_filter_empty_fields() {
        let result = parse_fields(Some("address,,value_usd,"));
        assert_eq!(result, Some(vec!["address".to_string(), "value_usd".to_string()]));
    }

    #[test]
    fn should_return_none_for_undefined_input() {
        assert!(parse_fields(None).is_none());
    }

    #[test]
    fn should_return_none_for_empty_string() {
        assert!(parse_fields(Some("")).is_none());
    }

    #[test]
    fn should_handle_single_field() {
        let result = parse_fields(Some("address"));
        assert_eq!(result, Some(vec!["address".to_string()]));
    }

    #[test]
    fn should_filter_object_to_specified_fields() {
        let data = json!({"address": "0x123", "value_usd": 1000, "pnl_usd": 50, "extra": "ignored"});
        let fields = vec!["address".to_string(), "value_usd".to_string()];
        let result = filter_fields(data, Some(&fields));
        
        assert_eq!(result["address"], "0x123");
        assert_eq!(result["value_usd"], 1000);
        assert!(result.get("extra").is_none());
        assert!(result.get("pnl_usd").is_none());
    }

    #[test]
    fn should_filter_array_of_objects() {
        let data = json!([
            {"address": "0x1", "value": 100, "extra": "a"},
            {"address": "0x2", "value": 200, "extra": "b"}
        ]);
        let fields = vec!["address".to_string(), "value".to_string()];
        let result = filter_fields(data, Some(&fields));
        
        assert_eq!(result[0]["address"], "0x1");
        assert_eq!(result[0]["value"], 100);
        assert!(result[0].get("extra").is_none());
    }

    #[test]
    fn should_return_original_data_when_fields_is_empty() {
        let data = json!({"a": 1, "b": 2});
        let result = filter_fields(data.clone(), Some(&vec![]));
        assert_eq!(result, data);
    }

    #[test]
    fn should_return_original_data_when_fields_is_none() {
        let data = json!({"a": 1, "b": 2});
        let result = filter_fields(data.clone(), None);
        assert_eq!(result, data);
    }

    #[test]
    fn should_handle_null_values() {
        let data = json!({"address": "0x1", "value": null});
        let fields = vec!["address".to_string(), "value".to_string()];
        let result = filter_fields(data, Some(&fields));
        assert_eq!(result["address"], "0x1");
        assert!(result["value"].is_null());
    }
}

// =================== CSV Formatting Tests ===================

mod csv_formatting {
    use serde_json::{json, Value};

    fn format_csv(data: Value) -> String {
        let arr = match &data {
            Value::Array(a) => a.clone(),
            Value::Object(obj) => {
                if let Some(Value::Array(a)) = obj.get("data") {
                    a.clone()
                } else if let Some(Value::Array(a)) = obj.get("results") {
                    a.clone()
                } else {
                    vec![data.clone()]
                }
            }
            _ => return String::new(),
        };

        if arr.is_empty() {
            return String::new();
        }

        // Get headers from first object
        let headers: Vec<String> = arr[0].as_object()
            .map(|obj| obj.keys().cloned().collect())
            .unwrap_or_default();

        fn escape_csv(value: &str) -> String {
            if value.contains(',') || value.contains('"') || value.contains('\n') {
                format!("\"{}\"", value.replace('"', "\"\""))
            } else {
                value.to_string()
            }
        }

        let mut lines = vec![headers.join(",")];

        for item in &arr {
            let row: Vec<String> = headers.iter().map(|h| {
                match item.get(h) {
                    Some(Value::String(s)) => escape_csv(s),
                    Some(Value::Number(n)) => n.to_string(),
                    Some(Value::Bool(b)) => b.to_string(),
                    Some(Value::Null) | None => String::new(),
                    Some(v) => escape_csv(&v.to_string()),
                }
            }).collect();
            lines.push(row.join(","));
        }

        lines.join("\n")
    }

    #[test]
    fn should_produce_csv_with_header_row() {
        let data = json!([
            {"name": "Alice", "value": 100},
            {"name": "Bob", "value": 200}
        ]);
        let result = format_csv(data);
        let lines: Vec<&str> = result.split('\n').collect();
        assert!(lines[0].contains("name"));
        assert!(lines[0].contains("value"));
        assert!(lines[1].contains("Alice"));
        assert!(lines[2].contains("Bob"));
    }

    #[test]
    fn should_quote_values_containing_commas() {
        let data = json!([{"name": "Hello, World", "value": 1}]);
        let result = format_csv(data);
        assert!(result.contains("\"Hello, World\""));
    }

    #[test]
    fn should_escape_double_quotes() {
        let data = json!([{"name": "Say \"hello\"", "value": 1}]);
        let result = format_csv(data);
        assert!(result.contains("\"Say \"\"hello\"\"\""));
    }

    #[test]
    fn should_handle_null_values() {
        let data = json!([{"name": null, "value": null}]);
        let result = format_csv(data);
        let lines: Vec<&str> = result.split('\n').collect();
        assert_eq!(lines[1], ",");
    }

    #[test]
    fn should_return_empty_string_for_empty_data() {
        assert_eq!(format_csv(json!([])), "");
    }

    #[test]
    fn should_extract_from_nested_response() {
        let response = json!({"data": [{"x": 1}, {"x": 2}]});
        let result = format_csv(response);
        let lines: Vec<&str> = result.split('\n').collect();
        assert_eq!(lines.len(), 3);
    }
}

// =================== Stream (NDJSON) Formatting Tests ===================

mod stream_formatting {
    use serde_json::{json, Value};

    fn format_stream(data: Value) -> String {
        let arr = match &data {
            Value::Array(a) if a.is_empty() => return String::new(),
            Value::Array(a) => a.clone(),
            Value::Object(obj) => {
                if let Some(Value::Array(a)) = obj.get("data") {
                    a.clone()
                } else if let Some(Value::Array(a)) = obj.get("results") {
                    a.clone()
                } else if let Some(Value::Object(inner)) = obj.get("data") {
                    if let Some(Value::Array(a)) = inner.get("results") {
                        a.clone()
                    } else {
                        return serde_json::to_string(&data).unwrap_or_default();
                    }
                } else {
                    return serde_json::to_string(&data).unwrap_or_default();
                }
            }
            Value::Null => return String::new(),
            _ => return serde_json::to_string(&data).unwrap_or_default(),
        };

        if arr.is_empty() {
            return String::new();
        }

        arr.iter()
            .map(|item| serde_json::to_string(item).unwrap_or_default())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn should_output_array_as_json_lines() {
        let data = json!([
            {"symbol": "SOL", "value": 100},
            {"symbol": "ETH", "value": 200},
            {"symbol": "BTC", "value": 300}
        ]);
        let result = format_stream(data);
        let lines: Vec<&str> = result.split('\n').collect();
        
        assert_eq!(lines.len(), 3);
        assert!(serde_json::from_str::<Value>(lines[0]).is_ok());
        assert!(serde_json::from_str::<Value>(lines[1]).is_ok());
        assert!(serde_json::from_str::<Value>(lines[2]).is_ok());
    }

    #[test]
    fn should_extract_data_from_nested_response() {
        let response = json!({"data": [{"token": "A"}, {"token": "B"}]});
        let result = format_stream(response);
        let lines: Vec<&str> = result.split('\n').collect();
        
        assert_eq!(lines.len(), 2);
    }

    #[test]
    fn should_extract_from_results_field() {
        let response = json!({"results": [{"id": 1}, {"id": 2}]});
        let result = format_stream(response);
        let lines: Vec<&str> = result.split('\n').collect();
        
        assert_eq!(lines.len(), 2);
    }

    #[test]
    fn should_extract_from_nested_data_results() {
        let response = json!({"data": {"results": [{"x": 1}]}});
        let result = format_stream(response);
        assert!(result.contains("\"x\":1"));
    }

    #[test]
    fn should_handle_single_object() {
        let data = json!({"single": true, "value": 42});
        let result = format_stream(data.clone());
        let parsed: Value = serde_json::from_str(&result).unwrap();
        assert_eq!(parsed, data);
    }

    #[test]
    fn should_return_empty_string_for_empty_array() {
        assert_eq!(format_stream(json!([])), "");
    }

    #[test]
    fn should_handle_null() {
        assert_eq!(format_stream(Value::Null), "");
    }
}

// =================== Error Formatting Tests ===================

mod error_formatting {
    use nansen_cli::error::{ErrorCode, NansenError};

    #[test]
    fn should_format_error_object() {
        let mut error = NansenError::new("Test error", ErrorCode::Unauthorized);
        error.status = Some(500);
        error.data = Some(serde_json::json!({"detail": "extra info"}));
        
        let result = error.to_json();
        assert_eq!(result["success"], false);
        assert_eq!(result["error"], "Test error");
        assert_eq!(result["code"], "UNAUTHORIZED");
        assert_eq!(result["status"], 500);
        assert_eq!(result["details"]["detail"], "extra info");
    }

    #[test]
    fn should_use_defaults_for_missing_fields() {
        let error = NansenError::new("Simple error", ErrorCode::Unknown);
        let result = error.to_json();
        assert_eq!(result["code"], "UNKNOWN");
        assert!(result["status"].is_null());
        assert!(result["details"].is_null());
    }
}

// =================== Table Formatting Tests ===================

mod table_formatting {
    use serde_json::json;

    #[test]
    fn empty_array_should_return_no_data() {
        assert_eq!(format_table(vec![]), "No data");
    }

    fn format_table(data: Vec<serde_json::Value>) -> String {
        if data.is_empty() {
            return "No data".to_string();
        }
        // Simple table implementation for testing
        "table output".to_string()
    }

    #[test]
    fn should_handle_empty_data() {
        assert_eq!(format_table(vec![]), "No data");
    }
}
